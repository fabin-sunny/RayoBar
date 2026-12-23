//! Pure navigation state makes focus-loss and toggle races testable without a compositor.
use crate::{Action, Message};
use rayobar_core::{
    config::General,
    events::{Intent, Mode},
};
use rayobar_search::{Engine, Hit, Update};
use std::sync::Arc;

use rayobar_metrics::{Monitor, Panel, Snapshot, history::History};

pub(crate) const INPUT_HEIGHT: f32 = 56.;
pub(crate) const ROW_HEIGHT: f32 = 48.;
const COMPACT_WIDTH: f32 = 500.;

pub struct Bar {
    pub trim_minutes: u32,
    pub epoch: u64,
    trimmed: bool,
    pub settings: Option<crate::settings::Draft>,
    pub flow: crate::review::Flow,
    pub monitor: Option<Monitor>,
    pub panel: Panel,
    pub snapshot: Option<Arc<Snapshot>>,
    pub history: History,
    pub sort: usize,
    pub search: Option<Arc<Engine>>,
    pub hits: Vec<Hit>,
    pub selected: usize,
    pub status: Option<String>,
    pub hint: bool,
    pub query: String,
    pub visible: bool,
    hide_on_blur: bool,
    theme_choice: rayobar_core::config::Theme,
    system_mode: iced::theme::Mode,
    pub theme: Option<iced::Theme>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Trim,
    Link(String),
    Launch(Action, Hit),
    Show,
    Hide,
    Quit,
    Focus,
    CheckBlur(u64),
    None,
}

impl Bar {
    pub fn new(options: &General) -> Self {
        Self {
            flow: Default::default(),
            settings: None,
            query: String::new(),
            trim_minutes: options.idle_trim_minutes,
            epoch: 0,
            trimmed: false,
            monitor: None,
            panel: Panel::Overview,
            snapshot: None,
            history: History::default(),
            sort: 0,
            search: None,
            hits: Vec::new(),
            selected: 0,
            status: None,
            hint: false,
            visible: false,
            hide_on_blur: options.hide_on_blur,
            theme_choice: options.theme,
            system_mode: iced::theme::Mode::None,
            theme: crate::theme::selected(options.theme, iced::theme::Mode::None),
        }
    }

    pub(crate) fn apply_theme(&mut self, choice: rayobar_core::config::Theme) {
        self.theme_choice = choice;
        self.theme = crate::theme::selected(choice, self.system_mode);
    }
    /// A hidden resident can receive watcher notices and late replies. Neither
    /// should change the geometry of the next empty bar.
    pub fn size(&self) -> iced::Size {
        if self.visible
            && let Some(height) = self.flow.web_height()
        {
            return iced::Size::new(584., INPUT_HEIGHT + height + 16.);
        }
        if self.visible && (self.query == "/settings" || self.metrics() || self.flow.active()) {
            return iced::Size::new(680., INPUT_HEIGHT + 420. + 16.);
        }
        let extra = if !self.visible || self.query.trim().is_empty() {
            0.
        } else if !self.hits.is_empty() {
            ROW_HEIGHT * self.hits.len() as f32 + 38.
        } else if self.status.is_some() || self.hint {
            38.
        } else {
            0.
        };
        iced::Size::new(COMPACT_WIDTH, INPUT_HEIGHT + extra)
    }

    fn input(&mut self, value: String) {
        self.flow.reset();
        if self.query == "/settings"
            && value != "/settings"
            && let Some(d) = &mut self.settings
        {
            d.key = Default::default()
        }
        self.query = value;
        self.selected = 0;
        self.hits.clear();
        self.status = None;
        let local = self.visible
            && self.query != "/settings"
            && !self.query.starts_with("/mcp ")
            && Mode::detect(&self.query) == Mode::Search
            && !self.query.trim().is_empty();
        if let Some(engine) = &self.search {
            engine.query(if local {
                self.query.clone()
            } else {
                String::new()
            });
        }
    }

    pub fn metrics(&self) -> bool {
        self.visible && Mode::detect(&self.query) == Mode::Metrics
    }
    pub fn update(&mut self, message: Message) -> Effect {
        let before = self.metrics().then_some(self.panel);
        let effect = self.transition(message);
        let after = self.metrics().then_some(self.panel);
        if before != after {
            self.snapshot = None;
            self.history = History::default();
            if let Some(m) = &self.monitor {
                m.display(after);
            }
        }
        effect
    }
    fn transition(&mut self, message: Message) -> Effect {
        match message {
            Message::SystemTheme(mode) => {
                self.system_mode = mode;
                self.apply_theme(self.theme_choice);
                Effect::None
            }
            Message::Resized => Effect::None,
            Message::Prefs(e) => crate::settings::update(self, e),
            Message::Review(id, event) if self.visible && id == self.flow.id => {
                self.flow.update(event)
            }
            Message::Activate(Action::Open) if self.visible && self.query.starts_with("/mcp ") => {
                self.flow.submit(Mode::Search, self.query[5..].trim());
                Effect::None
            }
            Message::Activate(Action::Open)
                if self.visible
                    && matches!(
                        Mode::detect(&self.query),
                        Mode::Command | Mode::Web | Mode::Explain
                    ) =>
            {
                self.flow.submit(
                    Mode::detect(&self.query),
                    self.query[Mode::detect(&self.query).prefix().trim().len()..].trim(),
                );
                Effect::None
            }
            Message::Terminate(pid)
                if self.metrics()
                    && self.panel == Panel::Processes
                    && self
                        .snapshot
                        .as_ref()
                        .is_some_and(|s| s.processes.iter().any(|p| p.pid == pid)) =>
            {
                self.flow.submit(Mode::Metrics, &pid.to_string());
                Effect::None
            }
            Message::Panel(panel) => {
                self.panel = panel;
                Effect::None
            }
            Message::Sort(i) => {
                self.sort = i;
                Effect::None
            }
            Message::Move(next) if self.metrics() => {
                let tabs = &crate::metrics::TABS;
                let index = tabs
                    .iter()
                    .position(|(p, _)| *p == self.panel)
                    .unwrap_or_default();
                self.panel = tabs[(index + if next { 1 } else { tabs.len() - 1 }) % tabs.len()].0;
                Effect::None
            }
            Message::Metrics(panel, sample) if self.metrics() && self.panel == panel => {
                if panel == Panel::Overview {
                    self.history.push(&sample);
                }
                self.snapshot = Some(sample);
                Effect::None
            }
            Message::Search(Update::Results {
                query,
                hits,
                complete,
            }) if self.visible && self.query == query => {
                self.selected = self
                    .hits
                    .get(self.selected)
                    .and_then(|old| hits.iter().position(|h| h.path == old.path))
                    .unwrap_or_default();
                self.status = hits.is_empty().then(|| {
                    if complete {
                        "No matches".into()
                    } else {
                        "Indexing files…".into()
                    }
                });
                self.hits = hits;
                Effect::None
            }
            Message::Search(Update::Notice(q, s)) if self.query == q => {
                self.status = Some(s.into());
                Effect::None
            }
            Message::Search(Update::WatchLimit) => {
                self.hint = true;
                Effect::None
            }
            Message::Search(Update::Unavailable) => {
                self.status = Some("Index unavailable".into());
                Effect::None
            }
            Message::Move(down) if !self.hits.is_empty() => {
                let n = self.hits.len();
                self.selected = (self.selected + if down { 1 } else { n - 1 }) % n;
                Effect::None
            }
            Message::Choose(i) if i < self.hits.len() => {
                self.selected = i;
                self.transition(Message::Activate(Action::Open))
            }
            Message::Activate(action) if self.visible => self
                .hits
                .get(self.selected)
                .cloned()
                .map_or(Effect::None, |h| Effect::Launch(action, h)),
            Message::Opened(Ok(path)) => {
                if let Some(search) = &self.search {
                    search.opened(path);
                }
                self.transition(Message::Hide)
            }
            Message::Opened(Err(e)) => {
                self.status = Some(e);
                self.hits.clear();
                Effect::None
            }
            Message::Remote(Intent::Quit) => self.flow.quit(),
            Message::Stopped => Effect::Quit,
            Message::Remote(Intent::Toggle) if self.visible => self.transition(Message::Hide),
            Message::Idle(id) if !self.visible && id == self.epoch => {
                if let Some(s) = &self.search {
                    s.trim();
                }
                self.trimmed = true;
                Effect::Trim
            }
            Message::Remote(intent) => {
                self.epoch = self.epoch.wrapping_add(1);
                if self.trimmed
                    && let Some(s) = &self.search
                {
                    s.resume();
                }
                self.trimmed = false;
                match intent {
                    Intent::Toggle => self.input(String::new()),
                    Intent::Show(Some(mode)) => self.input(mode.prefix().into()),
                    _ => {}
                }
                self.visible = true;
                Effect::Show
            }
            // Mapping a centered window under the pointer can send an initial
            // focus-out/focus-in pair. Only act on a sustained loss of focus.
            Message::Blur if self.visible && self.hide_on_blur => {
                self.epoch = self.epoch.wrapping_add(1);
                Effect::CheckBlur(self.epoch)
            }
            Message::BlurElapsed(epoch) if self.visible && epoch == self.epoch => {
                self.transition(Message::Hide)
            }
            Message::Hide if self.visible => {
                self.visible = false;
                self.hint = false;
                self.input(Mode::detect(&self.query).prefix().into());
                Effect::Hide
            }
            Message::Focus if self.visible => {
                self.epoch = self.epoch.wrapping_add(1);
                Effect::Focus
            }
            Message::Cycle(reverse) => {
                let modes = [
                    Mode::Search,
                    Mode::Command,
                    Mode::Web,
                    Mode::Metrics,
                    Mode::Explain,
                ];
                let i = modes
                    .iter()
                    .position(|m| *m == Mode::detect(&self.query))
                    .unwrap_or_default();
                let offset = if reverse { modes.len() - 1 } else { 1 };
                self.transition(Message::Remote(Intent::Show(Some(
                    modes[(i + offset) % modes.len()],
                ))))
            }
            Message::Edit(value) => {
                self.input(value);
                Effect::None
            }
            _ => Effect::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rayobar_core::config::Config;
    #[test]
    fn initial_blur_is_cancelled_by_focus_and_later_blur_hides() {
        let mut state = Bar::new(&Config::parse("").unwrap().general);
        let toggle = Message::Remote(Intent::Toggle);
        state.update(toggle.clone());
        let Effect::CheckBlur(initial) = state.update(Message::Blur) else {
            panic!()
        };
        state.update(Message::Focus);
        assert_eq!(state.update(Message::BlurElapsed(initial)), Effect::None);
        assert!(state.visible);
        let Effect::CheckBlur(later) = state.update(Message::Blur) else {
            panic!()
        };
        assert_eq!(state.update(Message::BlurElapsed(later)), Effect::Hide);
        state.update(toggle);
        assert_eq!(state.update(Message::BlurElapsed(later)), Effect::None);
        assert!(state.visible);
    }

    #[test]
    fn shortcut_opens_a_fresh_compact_bar_from_every_mode() {
        let mut state = Bar::new(&Config::parse("").unwrap().general);
        let toggle = Message::Remote(Intent::Toggle);
        let compact = iced::Size::new(500., 56.);
        for query in [
            "/sys",
            "/settings",
            "> list",
            "? private query",
            "/explain why",
            "file",
        ] {
            assert_eq!(state.update(toggle.clone()), Effect::Show);
            assert_eq!(state.query, "");
            assert_eq!(state.size(), compact);
            state.update(Message::Search(Update::WatchLimit));
            assert_eq!(state.size(), compact);
            state.update(Message::Edit(query.into()));
            if query == "/sys" || query == "/settings" {
                assert_eq!(state.size(), iced::Size::new(680., 492.));
            }
            assert_eq!(state.update(toggle.clone()), Effect::Hide);
            assert_eq!(state.size(), compact);
            assert_eq!(state.update(Message::Blur), Effect::None);
        }
    }

    #[test]
    fn explicit_modes_and_clearing_the_query_resize_the_bar() {
        let mut state = Bar::new(&Config::parse("").unwrap().general);
        state.update(Message::Remote(Intent::Show(Some(Mode::Metrics))));
        assert!(state.metrics());
        state.update(Message::Edit("file".into()));
        state.update(Message::Search(Update::Results {
            query: "file".into(),
            hits: vec![Hit {
                name: "file".into(),
                path: "/tmp/file".into(),
                kind: rayobar_search::Kind::File,
                score: 0,
            }],
            complete: true,
        }));
        assert_eq!(state.size(), iced::Size::new(500., 142.));
        state.update(Message::Edit(String::new()));
        assert_eq!(state.size(), iced::Size::new(500., 56.));
    }
}
