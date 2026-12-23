//! A single IO consumer owns proposal quotas and serializes shell jobs. Cancellation
//! drops a pending HTTP future but gives the command runner time to kill its group.
use rayobar_ai::{privacy::Network, provider::openai_compat::Chat};
use rayobar_core::{
    config::{Ai, Config},
    events::Mode,
    paths::Paths,
};
use rayobar_exec::{limits::Limits, plan::Review, policy::Policy, runner::Runner};
use rayobar_ui::{
    Message,
    review::{Event, Job, Work},
};
use std::{sync::Arc, time::Duration};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};

struct Worker {
    tools: rayobar_ai::tools::Local,
    web: rayobar_core::config::Web,
    cache: rayobar_web::Cache,
    ai: Ai,
    runner: Runner,
    limits: Limits,
}
// Only a submitted web job can use the standing permission. The network
// gate still checks offline mode, redaction, TLS and endpoint policy.
fn direct_web(ai: &Ai, mode: Mode) -> bool {
    mode == Mode::Web
        && ai.web_only
        && !ai.offline
        && ai.privacy_mode == rayobar_core::config::Privacy::CloudAllowed
}

pub fn start(
    config: &Config,
    paths: &Paths,
    rt: &tokio::runtime::Handle,
    monitor: rayobar_metrics::Monitor,
) -> anyhow::Result<(UnboundedSender<Job>, UnboundedReceiver<Message>)> {
    let (tx, mut rx) = mpsc::unbounded_channel::<Job>();
    let (reply, events) = mpsc::unbounded_channel();
    let mut worker = Worker {
        tools: rayobar_ai::tools::Local {
            monitor,
            data: paths.data.clone(),
        },
        web: config.web.clone(),
        cache: Default::default(),
        ai: config.ai.clone(),
        limits: Limits::default(),
        runner: Runner {
            policy: Policy::load(&paths.config.with_file_name(&config.exec.policy_file))?,
            home: paths.home.clone(),
            data: paths.data.clone(),
            enabled: config.ai.commands_enabled,
            timeout: Duration::from_secs(config.exec.timeout_s.into()),
        },
    };
    let path = paths.config.clone();
    let manifests = extension_paths(config, paths);
    let shortcut = config.general.hotkey.clone();
    let mut login = config.general.start_on_login;
    if !path.exists() && !config.ai.offline {
        let client = config.ai.clone();
        let ui = reply.clone();
        rt.spawn(async move {
            if rayobar_ai::provider::openai_compat::probe(&client).await {
                let _ = ui.send(Message::Prefs(rayobar_ui::settings::Edit::Found));
            }
        });
    }
    let consume = async move {
        while let Some(Job { id, work, cancel }) = rx.recv().await {
            let emit = |e| {
                let _ = reply.send(Message::Review(id, e));
            };
            let event = match work {
                Work::Inspect(input) => {
                    let paths = manifests.clone();
                    let data = worker.runner.data.clone();
                    match tokio::task::spawn_blocking(move || {
                        rayobar_mcp::Request::inspect(&paths, &data, &input)
                    })
                    .await
                    {
                        Ok(Ok(r)) => Event::Permission(Arc::new(r)),
                        Ok(Err(e)) => Event::Error(e.to_string()),
                        Err(_) => Event::Error("Extension worker failed".into()),
                    }
                }
                Work::Extension(request) => {
                    if worker.ai.offline {
                        Event::Error("Extensions are disabled while offline".into())
                    } else {
                        extension(
                            request,
                            manifests.clone(),
                            worker.runner.data.clone(),
                            cancel,
                        )
                        .await
                        .unwrap_or_else(|e| Event::Error(e.to_string()))
                    }
                }
                Work::Save(draft) => {
                    let file = path.clone();
                    let key = shortcut.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        crate::settings::save(*draft, &file, &key, login)
                    })
                    .await
                    .unwrap_or_else(|_| Err("Settings worker failed".into()));
                    if let Ok(config) = &result {
                        worker.ai = config.ai.clone();
                        worker.runner.enabled = worker.ai.commands_enabled;
                        worker.web = config.web.clone();
                        worker.cache = Default::default();
                        login = config.general.start_on_login;
                    }
                    let _ = reply.send(Message::Prefs(rayobar_ui::settings::Edit::Saved(
                        result.map(Arc::new),
                    )));
                    continue;
                }
                Work::Shutdown => {
                    let _ = reply.send(Message::Stopped);
                    break;
                }
                Work::Ask(mode, prompt) => {
                    let ui = reply.clone();
                    let direct = direct_web(&worker.ai, mode);
                    let net = Network::new(
                        &worker.ai,
                        worker.runner.home.clone(),
                        Box::new(move |s, tx| {
                            if direct {
                                let _ = tx.try_send(());
                            } else {
                                let _ = ui.send(Message::Review(id, Event::Payload(s, tx)));
                            }
                        }),
                    );
                    tokio::select! {biased; _=cancel=>continue, result=worker.ask(mode,prompt,&net)=>result.unwrap_or_else(|e|Event::Error(e.to_string()))}
                }
                Work::Run(review, token) => {
                    match worker
                        .runner
                        .run((*review).clone(), Some(token), cancel, |err, bytes| {
                            let prefix = if err { "[stderr] " } else { "" };
                            emit(Event::Chunk(format!(
                                "{prefix}{}",
                                String::from_utf8_lossy(bytes)
                            )));
                        })
                        .await
                    {
                        Ok(r) => Event::Finished(
                            r.code == Some(0),
                            format!(
                                "Exit {}   {} {}",
                                r.code.map_or("signal".into(), |c| c.to_string()),
                                if r.truncated { "Output capped" } else { "" },
                                r.undo.unwrap_or_default()
                            ),
                        ),
                        Err(e) => Event::Error(e.to_string()),
                    }
                }
            };
            emit(event);
        }
    };
    rt.spawn(consume);
    Ok((tx, events))
}
impl Worker {
    async fn ask(
        &mut self,
        mode: Mode,
        prompt: String,
        network: &Network,
    ) -> anyhow::Result<Event> {
        // No key lookup, local observations or planner context outside a web request.
        if self.ai.web_only && mode != Mode::Web {
            anyhow::bail!("Web overviews only. Type ? followed by a question to search.");
        }
        let ai = self.ai.clone();
        let providers = if mode == Mode::Web {
            self.web.providers.clone()
        } else {
            vec![]
        };
        let credentials = if mode != Mode::Metrics {
            tokio::task::spawn_blocking(move || crate::settings::keys(ai, providers)).await?
        } else {
            Default::default()
        };
        let chat = Chat {
            ai: &self.ai,
            network,
            key: credentials.ai.as_deref(),
        };
        if mode == Mode::Web {
            use rayobar_core::config::{Provider, WebProvider};
            let keys = |k| match k {
                WebProvider::Brave => credentials.brave.clone(),
                WebProvider::Tavily => credentials.tavily.clone(),
                _ => None,
            };
            let model =
                (self.ai.provider != Provider::None).then_some((&chat, self.ai.model.as_str()));
            let page = self
                .cache
                .answer(&self.web, network, &prompt, &keys, model)
                .await
                .map_err(anyhow::Error::msg)?;
            return Ok(Event::Page(Arc::new(page)));
        }
        let mut explanation = None;
        let mut model = self.ai.model.clone();
        let mut plan = match mode {
            Mode::Explain => {
                if self.ai.commands_enabled {
                    self.limits.request(self.ai.max_proposals_per_minute)?;
                }
                let turn = rayobar_ai::agent_loop::explain(
                    &chat,
                    &self.tools,
                    &model,
                    &prompt,
                    self.ai.commands_enabled,
                )
                .await?;
                explanation = turn.answer;
                let Some(plan) = turn.plan else {
                    return Ok(Event::Explanation(explanation.unwrap_or_default(), None));
                };
                plan
            }
            Mode::Metrics if self.ai.commands_enabled => {
                self.limits.request(self.ai.max_proposals_per_minute)?;
                model = "RayoBar process list".into();
                rayobar_exec::plan::terminate(prompt.parse()?)?
            }
            Mode::Command if self.ai.commands_enabled => {
                self.limits.request(self.ai.max_proposals_per_minute)?;
                let body = rayobar_ai::planner_request(&self.ai.model, &prompt, &self.runner.home);
                rayobar_ai::plan(&chat, body).await?
            }
            _ => return Err(rayobar_ai::Error::Disabled.into()),
        };
        self.limits.proposal(&plan)?;
        plan.add_previews();
        let review = Review {
            plan,
            index: 0,
            cwd: self.runner.home.clone(),
            prompt,
            model,
            preview: false,
        };
        let data = self.runner.data.clone();
        let r = review.clone();
        tokio::task::spawn_blocking(move || {
            rayobar_exec::audit::append(&data, serde_json::json!({"proposal":r,"approval":false}))
        })
        .await??;
        Ok(match explanation {
            Some(text) => Event::Explanation(text, Some(Arc::new(review))),
            None => Event::Planned(Arc::new(review)),
        })
    }
}

use std::path::PathBuf;
pub fn extension_paths(config: &Config, paths: &Paths) -> Vec<PathBuf> {
    config
        .extensions
        .list
        .iter()
        .map(|p| paths.config.with_file_name(p))
        .collect()
}

/// Grant writes and executable hashing run on the blocking pool. Audit names
/// and outcomes only. Arguments and tool output can contain private records.
async fn extension(
    request: Arc<rayobar_mcp::Request>,
    paths: Vec<PathBuf>,
    data: PathBuf,
    cancel: tokio::sync::oneshot::Receiver<()>,
) -> anyhow::Result<Event> {
    use rayobar_mcp::Stage;
    let log = |event: &'static str| {
        let dir = data.clone();
        let value = serde_json::json!({"mcp":request.name(),"tool":request.tool(),"event":event,"server_id":&request.fingerprint()[..16]});
        tokio::task::spawn_blocking(move || rayobar_exec::audit::append(&dir, value))
    };
    let r = (*request).clone();
    let root = data.clone();
    if r.stage() != Stage::Invoke {
        log(if r.stage() == Stage::Extension {
            "trust extension click"
        } else {
            "allow tool click"
        })
        .await??;
        let next = tokio::task::spawn_blocking(move || r.grant_click(&paths, &root)).await??;
        return Ok(Event::Permission(Arc::new(next)));
    }
    log("invoke requested").await??;
    let verified = tokio::task::spawn_blocking(move || r.invoke_click(&paths, &root)).await??;
    let result = rayobar_exec::extension::invoke(verified, cancel).await;
    log(if result.is_ok() {
        "response received"
    } else {
        "failed or cancelled"
    })
    .await??;
    Ok(Event::ToolOutput(result?))
}

#[tokio::test]
async fn web_only_rejects_local_modes_before_a_request() {
    let c = Config::parse("[ai]\nweb_only=true\noffline=true").unwrap();
    let root = std::env::temp_dir().join(format!("rayobar-unused-{}", std::process::id()));
    let paths = Paths {
        home: root.clone(),
        data: root.clone(),
        config: root.join("config.toml"),
        cache: root,
    };
    let monitor = rayobar_metrics::Monitor::start(c.metrics.clone(), |_| {}, |_, _| {}).unwrap();
    let (jobs, mut replies) =
        start(&c, &paths, &tokio::runtime::Handle::current(), monitor).unwrap();
    for mode in [Mode::Explain, Mode::Command, Mode::Metrics] {
        let (_hold, cancel) = tokio::sync::oneshot::channel();
        jobs.send(Job {
            id: 1,
            work: Work::Ask(mode, "demo".into()),
            cancel,
        })
        .unwrap();
        let Some(Message::Review(1, Event::Error(reason))) = replies.recv().await else {
            panic!("unexpected worker response");
        };
        assert!(reason.starts_with("Web overviews only"));
    }
}

#[test]
fn direct_submission_is_limited_to_web_only_jobs() {
    let mut ai = Config::parse("[ai]\nprivacy_mode='cloud_allowed'\nweb_only=true")
        .unwrap()
        .ai;
    assert!(direct_web(&ai, Mode::Web));
    for mode in [Mode::Search, Mode::Explain, Mode::Command, Mode::Metrics] {
        assert!(!direct_web(&ai, mode));
    }
    ai.offline = true;
    assert!(!direct_web(&ai, Mode::Web));
    ai.offline = false;
    ai.web_only = false;
    assert!(!direct_web(&ai, Mode::Web));
    ai.web_only = true;
    for privacy in [
        rayobar_core::config::Privacy::LocalOnly,
        rayobar_core::config::Privacy::AskEachTime,
    ] {
        ai.privacy_mode = privacy;
        assert!(!direct_web(&ai, Mode::Web));
    }
}
