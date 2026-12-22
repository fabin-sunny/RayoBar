//! Keep input events distinct from remote requests so later approval can require real input.
use rayobar_core::events::Intent;
#[derive(Debug, Clone)]
pub enum Message {
    Idle(u64),
    SystemTheme(iced::theme::Mode),
    Resized,
    Prefs(crate::settings::Edit),
    Terminate(u32),
    Stopped,
    Review(u64, crate::review::Event),
    Metrics(
        rayobar_metrics::Panel,
        std::sync::Arc<rayobar_metrics::Snapshot>,
    ),
    Panel(rayobar_metrics::Panel),
    Sort(usize),
    Search(rayobar_search::Update),
    Move(bool),
    Choose(usize),
    Activate(Action),
    Opened(Result<String, String>),
    Remote(Intent),
    Edit(String),
    Hide,
    Blur,
    BlurElapsed(u64),
    Focus,
    Cycle(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Open,
    Reveal,
    Copy,
    Terminal,
}
