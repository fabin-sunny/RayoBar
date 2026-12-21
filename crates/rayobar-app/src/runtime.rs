//! Move the single consumer into an iced stream once. The UI sleeps when no intents arrive.
use iced::{Task, futures::stream, widget::operation};
use rayobar_core::{config::Config, events::Intent};
use rayobar_metrics::Monitor;
use rayobar_search::{Engine, Hit, Kind, Update};
use rayobar_ui::{Action, Bar, Message};
use std::cell::RefCell;
use std::sync::Arc;
use tokio::sync::mpsc::Receiver;

pub struct Boot {
    config: Config,
    engine: Arc<Engine>,
    monitor: Monitor,
    metrics: RefCell<Option<Receiver<Message>>>,
    updates: RefCell<Option<Receiver<Update>>>,
    rx: RefCell<Option<Receiver<Intent>>>,
}

impl Boot {
    pub fn new(
        config: Config,
        rx: Receiver<Intent>,
        paths: &rayobar_core::paths::Paths,
    ) -> std::io::Result<Self> {
        let (tx, updates) = tokio::sync::mpsc::channel(16);
        let engine = Engine::start(&config.search, paths, move |update| {
            let _ = tx.blocking_send(update);
        })?;
        let (events, metrics) = tokio::sync::mpsc::channel(2);
        let monitor = Monitor::start(move |panel, sample| {
            let _ = events.try_send(Message::Metrics(panel, sample));
        })?;
        Ok(Self {
            monitor,
            metrics: RefCell::new(Some(metrics)),
            engine: Arc::new(engine),
            updates: RefCell::new(Some(updates)),
            config,
            rx: RefCell::new(Some(rx)),
        })
    }
    pub fn start(&self) -> (Bar, Task<Message>) {
        let task = match self.rx.take() {
            Some(rx) => Task::run(
                stream::unfold(rx, |mut rx| async move {
                    rx.recv().await.map(|intent| (intent, rx))
                }),
                Message::Remote,
            ),
            None => Task::none(),
        };
        let mut bar = Bar::new(&self.config.general);
        bar.search = Some(self.engine.clone());
        let search = self.updates.take().map_or_else(Task::none, |rx| {
            Task::run(
                stream::unfold(rx, |mut rx| async move {
                    rx.recv().await.map(|update| (update, rx))
                }),
                Message::Search,
            )
        });
        bar.monitor = Some(self.monitor.clone());
        let metrics = self.metrics.take().map_or_else(Task::none, |rx| {
            Task::stream(stream::unfold(rx, |mut rx| async move {
                rx.recv().await.map(|value| (value, rx))
            }))
        });
        (bar, Task::batch([task, search, metrics]))
    }
}

pub fn focus<T: 'static>() -> Task<T> {
    operation::focus("query").chain(operation::move_cursor_to_end("query"))
}

pub fn shortcut_unavailable() {
    tracing::warn!("Global hotkey unavailable");
    eprintln!("Hotkey unavailable. Bind 'rayobar toggle' in desktop settings.");
}

pub fn launch(action: Action, hit: Hit) -> Task<Message> {
    if action == Action::Copy {
        return iced::clipboard::write(hit.path).chain(Task::done(Message::Hide));
    }
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                use rayobar_exec::desktop;
                let path = std::path::Path::new(&hit.path);
                let result = match action {
                    Action::Open => desktop::open(path, hit.kind == Kind::App),
                    Action::Reveal => desktop::reveal(path),
                    Action::Terminal => desktop::terminal(path),
                    Action::Copy => return Err("Invalid action".to_owned()),
                };
                result
                    .map(|_| hit.path)
                    .map_err(|_| "Could not open this item".to_owned())
            })
            .await
            .unwrap_or_else(|_| Err("Desktop integration stopped".to_owned()))
        },
        Message::Opened,
    )
}
