//! UI revisions invalidate late responses and clicks. Only this view can turn a Run
//! button event into a single-use capability. Dropping a job cancels the worker.
use crate::{Action, Effect, Message, glass};
use iced::{
    Element, Font,
    widget::{column, row, scrollable, text, text_input},
};
use rayobar_core::events::Mode;
use rayobar_exec::{approval::Approval, plan::Review, risk::Risk};
use rayobar_search::{Hit, Kind};
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot};

#[path = "web_answer.rs"]
mod web;

pub enum Work {
    Inspect(String),
    Extension(Arc<rayobar_mcp::Request>),
    Save(Box<crate::settings::Draft>),
    Shutdown,
    Ask(Mode, String),
    Run(Arc<Review>, Approval),
}
pub struct Job {
    pub id: u64,
    pub work: Work,
    pub cancel: oneshot::Receiver<()>,
}
#[derive(Debug, Clone)]
pub enum Event {
    Permission(Arc<rayobar_mcp::Request>),
    ExtensionClick,
    ToolOutput(String),
    Explanation(String, Option<Arc<Review>>),
    Page(Arc<rayobar_web::Page>),
    Link(usize),
    Details,
    SourcesOnly(mpsc::Sender<()>),
    RetryWeb,
    Payload(String, mpsc::Sender<()>),
    Send(mpsc::Sender<()>),
    Planned(Arc<Review>),
    Error(String),
    Chunk(String),
    Finished(bool, String),
    Confirm(String),
    Run,
    Arm,
    Preview,
    Next,
    Copy,
    Terminal,
    Cancel,
}
#[derive(Default)]
pub struct Flow {
    extension: Option<Arc<rayobar_mcp::Request>>,
    explanation: Option<String>,
    web_prompt: Option<String>,
    detailed: bool,
    page: Option<Arc<rayobar_web::Page>>,
    payload: Option<(String, mpsc::Sender<()>)>,
    pub id: u64,
    pub jobs: Option<mpsc::UnboundedSender<Job>>,
    review: Option<Arc<Review>>,
    cancel: Option<oneshot::Sender<()>>,
    confirmation: Option<String>,
    output: String,
    status: String,
    success: bool,
}
impl Flow {
    pub fn reset(&mut self) {
        *self = Self {
            id: self.id.wrapping_add(1),
            jobs: self.jobs.take(),
            ..Self::default()
        };
    }
    pub fn quit(&mut self) -> Effect {
        self.reset();
        self.start(Work::Shutdown);
        if self.cancel.is_some() {
            Effect::None
        } else {
            Effect::Quit
        }
    }
    pub fn web_height(&self) -> Option<f32> {
        self.web_prompt.as_ref()?;
        Some(
            if self.page.is_some()
                || self.detailed
                || self
                    .payload
                    .as_ref()
                    .is_some_and(|(s, _)| web::is_overview(s))
            {
                342.
            } else {
                154.
            },
        )
    }
    pub fn active(&self) -> bool {
        self.extension.is_some()
            || self.explanation.is_some()
            || self.page.is_some()
            || self.review.is_some()
            || !self.status.is_empty()
    }
    pub fn submit(&mut self, mode: Mode, prompt: &str) {
        if self.active() {
            return;
        }
        self.reset();
        if mode == Mode::Web {
            self.web_prompt = Some(prompt.into());
        }
        if prompt.is_empty() {
            self.status = "Enter a request".into();
            return;
        }
        self.status = if mode == Mode::Web {
            "Searching the web…"
        } else {
            "Preparing request…"
        }
        .into();
        if mode == Mode::Search {
            self.start(Work::Inspect(prompt.to_owned()));
        } else {
            self.start(Work::Ask(mode, prompt.to_owned()));
        }
    }
    fn start(&mut self, work: Work) {
        let (tx, cancel) = oneshot::channel();
        self.cancel = Some(tx);
        if self.jobs.as_ref().is_none_or(|j| {
            j.send(Job {
                id: self.id,
                work,
                cancel,
            })
            .is_err()
        }) {
            self.cancel = None;
            self.status = "Worker unavailable".into();
        }
    }
    fn replace(&mut self, review: Arc<Review>) {
        self.reset();
        self.review = Some(review)
    }
    pub fn update(&mut self, event: Event) -> Effect {
        match event {
            Event::Permission(request) if self.cancel.is_some() => {
                self.reset();
                self.extension = Some(request);
            }
            Event::ToolOutput(value) if self.cancel.is_some() => {
                self.reset();
                self.status = "Untrusted extension output".into();
                self.output = value;
            }
            Event::ExtensionClick if self.extension.is_some() && self.cancel.is_none() => {
                if let Some(request) = self.extension.take() {
                    self.reset();
                    self.status = "Checking extension…".into();
                    self.start(Work::Extension(request));
                }
            }
            Event::Explanation(text, r) if self.cancel.is_some() => {
                self.reset();
                self.explanation = Some(text);
                self.review = r
            }
            Event::Page(p) if self.cancel.is_some() => {
                let prompt = self.web_prompt.take();
                self.reset();
                self.web_prompt = prompt;
                self.page = Some(p);
                return Effect::Focus;
            }
            Event::Details if self.payload.is_some() || self.page.is_some() => {
                self.detailed = !self.detailed;
                return Effect::Focus;
            }
            Event::RetryWeb
                if self.page.as_ref().is_some_and(|p| {
                    matches!(p.overview, rayobar_web::Overview::Unavailable(_))
                }) =>
            {
                if let Some(prompt) = self.web_prompt.take() {
                    self.reset();
                    self.submit(Mode::Web, &prompt);
                }
            }
            Event::SourcesOnly(tx)
                if self.web_prompt.is_some()
                    && self
                        .payload
                        .as_ref()
                        .is_some_and(|(_, expected)| expected.same_channel(&tx)) =>
            {
                self.payload = None;
                self.status = "Loading sources…".into();
            }
            Event::Link(i) => {
                if let Some(source) = self.page.as_ref().and_then(|p| p.sources.get(i)) {
                    return Effect::Link(source.url.clone());
                }
            }
            Event::Payload(s, tx) if self.cancel.is_some() => {
                self.detailed = false;
                self.payload = Some((s, tx));
                self.status = "Credentials are excluded from this preview.".into()
            }
            Event::Send(tx)
                if self
                    .payload
                    .as_ref()
                    .is_some_and(|(_, expected)| expected.same_channel(&tx)) =>
            {
                self.payload = None;
                let _ = tx.try_send(());
                self.status = "Waiting for response…".into()
            }
            Event::Planned(r) if self.cancel.is_some() => self.replace(r),
            Event::Chunk(s) if self.cancel.is_some() => {
                self.output.push_str(&s);
                if self.output.len() > 32768 {
                    self.output
                        .drain(..self.output.ceil_char_boundary(self.output.len() - 32768));
                }
            }
            Event::Error(s) => {
                self.cancel = None;
                self.status = s
            }
            Event::Finished(ok, s) => {
                self.cancel = None;
                self.status = s;
                self.success = ok
            }
            Event::Cancel => {
                self.reset();
                return Effect::Focus;
            }
            _ if self.cancel.is_some() => (),
            e => {
                let Some(r) = self.review.clone() else {
                    return Effect::None;
                };
                let Ok(risk) = r.risk() else {
                    return Effect::None;
                };
                let high = risk >= Risk::Destructive;
                let confirmed = self.confirmation.as_deref() == Some("RUN");
                match e {
                    Event::Confirm(s) if self.confirmation.is_some() => self.confirmation = Some(s),
                    Event::Arm if high => self.confirmation = Some(String::new()),
                    Event::Copy | Event::Terminal if risk == Risk::Privileged && confirmed => {
                        let copy = matches!(e, Event::Copy);
                        let path = if copy {
                            r.command().unwrap_or_default().to_owned()
                        } else {
                            r.cwd.display().to_string()
                        };
                        self.reset();
                        return Effect::Launch(
                            if copy { Action::Copy } else { Action::Terminal },
                            Hit {
                                name: String::new(),
                                kind: Kind::Folder,
                                score: 0,
                                path,
                            },
                        );
                    }
                    Event::Run if !high || confirmed => {
                        match Approval::from_run_click(
                            &r,
                            self.confirmation.as_deref().unwrap_or_default(),
                        ) {
                            Ok(token) => {
                                self.replace(r.clone());
                                self.status = "Running…".into();
                                self.start(Work::Run(r, token));
                            }
                            Err(e) => self.status = e.to_string(),
                        }
                    }
                    Event::Preview => {
                        let mut next = (*r).clone();
                        next.preview = !r.preview;
                        if next.risk().is_ok() {
                            self.replace(Arc::new(next))
                        } else {
                            self.status = "No safe dry run available".into()
                        }
                    }
                    Event::Next
                        if self.success && !r.preview && r.index + 1 < r.plan.steps.len() =>
                    {
                        let mut next = (*r).clone();
                        next.index += 1;
                        self.replace(Arc::new(next));
                    }
                    _ => (),
                }
            }
        }
        Effect::None
    }
}

pub fn view(f: &Flow) -> Element<'_, Message> {
    if f.web_prompt.is_some() {
        return web::view(f);
    }
    let msg = move |e| Message::Review(f.id, e);
    let mut body = column![].spacing(9);
    let mut actions = row![
        glass::action("Cancel")
            .on_press(msg(Event::Cancel))
            .style(glass::quiet)
    ]
    .spacing(8);
    if let Some(request) = &f.extension {
        use rayobar_mcp::Stage;
        body=body.push(text(format!("{}  /  {}",request.name(),request.tool())).size(20))
            .push(text("This program runs as you and can access your files and network. Only grant access to software you trust."))
            .push(text(request.preview()).font(Font::MONOSPACE).size(13));
        let label = match request.stage() {
            Stage::Extension => "Trust extension",
            Stage::Tool => "Allow tool",
            Stage::Invoke => "Invoke once",
        };
        actions = actions.push(glass::action(label).on_press(msg(Event::ExtensionClick)));
    }
    if let Some((s, tx)) = &f.payload {
        body = body
            .push(text("What will be sent").size(20))
            .push(text(s).font(Font::MONOSPACE).size(13));
        actions = actions.push(glass::action("Send once").on_press(msg(Event::Send(tx.clone()))));
    }
    if let Some(text_body) = &f.explanation {
        body = body
            .push(text("System explanation").size(19))
            .push(text(text_body));
        if f.review.is_some() {
            body = body.push(text("Proposed change · check before running").size(14));
        }
    }
    if let Some(r) = &f.review {
        if let Some(q) = &r.plan.clarifying_question {
            body = body.push(text(q));
        }
        if let (Ok(s), Ok(cmd), Ok(risk)) = (r.step(), r.command(), r.risk()) {
            body = body
                .push(
                    text(format!(
                        "{risk:?}   ·   {:?}   ·   Step {} / {}  {}",
                        r.plan.shell,
                        r.index + 1,
                        r.plan.steps.len(),
                        if r.preview { "·   DRY RUN" } else { "" }
                    ))
                    .style(move |t: &iced::Theme| text::Style {
                        color: Some(match risk {
                            Risk::ReadOnly => t.palette().success,
                            Risk::Modifies => t.palette().warning,
                            _ => t.palette().danger,
                        }),
                    }),
                )
                .push(text(format!("In {}", r.cwd.display())).size(14))
                .push(text(cmd).font(Font::MONOSPACE).size(18))
                .push(text(&s.explanation))
                .push(text(&s.expected_effects))
                .push(
                    text(format!(
                        "Reported writes   {}",
                        if s.writes_paths.is_empty() {
                            "None listed".into()
                        } else {
                            s.writes_paths.join(", ")
                        }
                    ))
                    .size(14),
                );
            for a in &r.plan.assumptions {
                body = body.push(text(format!("Assumes   {a}")).size(14));
            }
            if f.cancel.is_none() {
                if r.preview || s.dry_run_command.is_some() {
                    actions = actions.push(
                        glass::action(if r.preview {
                            "Back to command"
                        } else {
                            "Dry run"
                        })
                        .on_press(msg(Event::Preview))
                        .style(glass::quiet),
                    )
                } else {
                    body = body.push(text("Dry run unavailable").size(14))
                }
                if risk >= Risk::Destructive && f.confirmation.is_none() {
                    actions = actions.push(
                        glass::action("Confirm…")
                            .on_press(msg(Event::Arm))
                            .style(glass::danger),
                    )
                } else {
                    if let Some(value) = &f.confirmation {
                        body = body.push(
                            text_input("Type RUN to confirm", value)
                                .style(glass::field)
                                .on_input(move |s| msg(Event::Confirm(s)))
                                .padding(8),
                        );
                    }
                    let allowed =
                        risk < Risk::Destructive || f.confirmation.as_deref() == Some("RUN");
                    if risk == Risk::Privileged {
                        body=body.push(text("Requires administrator access. RayoBar can open an empty terminal only."));
                        actions = actions
                            .push(
                                glass::action("Copy command")
                                    .on_press_maybe(allowed.then(|| msg(Event::Copy))),
                            )
                            .push(
                                glass::action("Open terminal")
                                    .on_press_maybe(allowed.then(|| msg(Event::Terminal))),
                            );
                    } else {
                        actions = actions.push(
                            glass::action(if r.preview { "Run preview" } else { "Run" })
                                .on_press_maybe(allowed.then(|| msg(Event::Run))),
                        )
                    }
                }
                if f.success && !r.preview && r.index + 1 < r.plan.steps.len() {
                    actions = actions.push(glass::action("Next step").on_press(msg(Event::Next)))
                }
            }
        }
    }
    if !f.output.is_empty() {
        body = body.push(text(&f.output).size(13).font(Font::MONOSPACE))
    }
    column![
        scrollable(body.width(iced::Fill)).height(iced::Fill),
        text(&f.status).size(14),
        actions
    ]
    .height(420)
    .spacing(8)
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sources_only_drops_consent_and_keeps_links_bound_to_results() {
        let mut flow = Flow::default();
        let (jobs, mut rx) = mpsc::unbounded_channel();
        flow.jobs = Some(jobs);
        flow.submit(Mode::Web, "test");
        let _job = rx.try_recv().unwrap();
        let (permit, mut grants) = mpsc::channel(1);
        flow.update(Event::Payload(
            "POST https://example.org/chat/completions".into(),
            permit.clone(),
        ));
        flow.update(Event::SourcesOnly(permit));
        assert_eq!(
            grants.try_recv(),
            Err(mpsc::error::TryRecvError::Disconnected)
        );
        let source = rayobar_web::Source {
            title: "Source".into(),
            snippet: "Snippet".into(),
            url: "https://example.org/page".into(),
        };
        flow.update(Event::Page(Arc::new(rayobar_web::Page {
            overview: rayobar_web::Overview::Off,
            sources: vec![source],
        })));
        assert_eq!(flow.update(Event::Link(1)), Effect::None);
        assert_eq!(
            flow.update(Event::Link(0)),
            Effect::Link("https://example.org/page".into())
        );
        flow.update(Event::RetryWeb);
        assert!(rx.try_recv().is_err());
    }
    #[test]
    fn stale_clicks_and_enter_cannot_authorize() {
        let mut bar = crate::Bar::new(&rayobar_core::config::Config::parse("").unwrap().general);
        bar.visible = true;
        let (tx, mut rx) = mpsc::unbounded_channel();
        bar.flow.jobs = Some(tx);
        bar.update(Message::Edit("> list".into()));
        bar.update(Message::Activate(Action::Open));
        let id = rx.try_recv().unwrap().id;
        let mut plan: rayobar_exec::plan::Plan = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/planner_outputs/list.json"
        ))
        .unwrap();
        plan.steps[0].command = "rm -rf /".into();
        let r = Review {
            plan,
            cwd: std::env::temp_dir(),
            index: 0,
            preview: false,
            prompt: "".into(),
            model: "mock".into(),
        };
        bar.update(Message::Review(id, Event::Planned(Arc::new(r))));
        let rev = bar.flow.id;
        bar.update(Message::Activate(Action::Open));
        for event in [
            Event::Run,
            Event::Arm,
            Event::Run,
            Event::Confirm("RUN".into()),
        ] {
            bar.update(Message::Review(rev, event));
        }
        bar.update(Message::Review(id, Event::Run));
        assert!(rx.try_recv().is_err());
        bar.update(Message::Review(rev, Event::Run));
        assert!(matches!(rx.try_recv().unwrap().work, Work::Run(..)));
        bar.update(Message::Review(rev, Event::Run));
        assert!(rx.try_recv().is_err());
    }
}
