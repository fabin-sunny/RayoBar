//! Move the single consumer into an iced stream once. The UI sleeps when no intents arrive.
use iced::{Task, futures::stream, widget::operation};
use rayobar_core::{config::Config, events::Intent};
use rayobar_ui::{Bar, Message};
use std::cell::RefCell;
use tokio::sync::mpsc::Receiver;

pub struct Boot {
    config: Config,
    rx: RefCell<Option<Receiver<Intent>>>,
}

impl Boot {
    pub fn new(config: Config, rx: Receiver<Intent>) -> Self {
        Self {
            config,
            rx: RefCell::new(Some(rx)),
        }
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
        (Bar::new(&self.config.general), task)
    }
}

pub fn focus<T: 'static>() -> Task<T> {
    operation::focus("query").chain(operation::move_cursor_to_end("query"))
}

pub fn shortcut_unavailable() {
    tracing::warn!("Global hotkey unavailable");
    eprintln!("Hotkey unavailable. Bind 'rayobar toggle' in desktop settings.");
}
