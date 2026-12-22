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
    rt.spawn(async move{
        while let Some(Job{id,work,cancel})=rx.recv().await{
            let emit=|e|{let _=reply.send(Message::Review(id,e));};
            let event=match work{
                Work::Shutdown=>{let _=reply.send(Message::Stopped);break},
                Work::Ask(mode,prompt)=>{
                    let ui=reply.clone();
                    let net=Network::new(&worker.ai,worker.runner.home.clone(),Box::new(move|s,tx|{let _=ui.send(Message::Review(id,Event::Payload(s,tx)));}));
                    tokio::select!{biased; _=cancel=>continue, result=worker.ask(mode,prompt,&net)=>result.unwrap_or_else(|e|Event::Error(e.to_string()))}
                }
                Work::Run(review,token)=>{
                    match worker.runner.run((*review).clone(),Some(token),cancel,|err,bytes|{
                        let prefix=if err{"[stderr] "}else{""};emit(Event::Chunk(format!("{prefix}{}",String::from_utf8_lossy(bytes))));
                    }).await{
                        Ok(r)=>Event::Finished(r.code==Some(0),format!("Exit {}   {} {}",r.code.map_or("signal".into(),|c|c.to_string()),if r.truncated{"Output capped"}else{""},r.undo.unwrap_or_default())),
                        Err(e)=>Event::Error(e.to_string())
                    }
                }
            };
            emit(event);
        }
    });
    Ok((tx, events))
}
impl Worker {
    async fn ask(
        &mut self,
        mode: Mode,
        prompt: String,
        network: &Network,
    ) -> anyhow::Result<Event> {
        let chat = Chat {
            ai: &self.ai,
            network,
            key: None,
        };
        if mode == Mode::Web {
            use rayobar_core::config::{Provider, WebProvider};
            let keys = |k| match k {
                WebProvider::Brave => std::env::var("RAYOBAR_BRAVE_KEY").ok(),
                WebProvider::Tavily => std::env::var("RAYOBAR_TAVILY_KEY").ok(),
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
