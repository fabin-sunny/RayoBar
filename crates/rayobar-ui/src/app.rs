//! Pure navigation state makes focus-loss and toggle races testable without a compositor.
use crate::Message;
use rayobar_core::{
    config::{General, Theme},
    events::{Intent, Mode},
};

pub struct Bar {
    pub query: String,
    pub visible: bool,
    hide_on_blur: bool,
    pub theme: Option<iced::Theme>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    Show,
    Hide,
    Quit,
    Focus,
    None,
}

impl Bar {
    pub fn new(options: &General) -> Self {
        Self {
            query: String::new(),
            visible: false,
            hide_on_blur: options.hide_on_blur,
            theme: match options.theme {
                Theme::Dark => Some(iced::Theme::Dark),
                Theme::Light => Some(iced::Theme::Light),
                Theme::System => None,
            },
        }
    }

    pub fn update(&mut self, message: Message) -> Effect {
        match message {
            Message::Remote(Intent::Quit) => Effect::Quit,
            Message::Remote(Intent::Toggle) if self.visible => self.update(Message::Hide),
            Message::Remote(intent) => {
                if let Intent::Show(Some(mode)) = intent {
                    self.query = mode.prefix().into();
                }
                self.visible = true;
                Effect::Show
            }
            Message::Blur if !self.hide_on_blur => Effect::None,
            Message::Blur | Message::Hide if self.visible => {
                self.visible = false;
                self.query = Mode::detect(&self.query).prefix().into();
                Effect::Hide
            }
            Message::Focus if self.visible => Effect::Focus,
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
                self.update(Message::Remote(Intent::Show(Some(
                    modes[(i + offset) % modes.len()],
                ))))
            }
            Message::Edit(value) => {
                self.query = value;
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
    fn toggle_remembers_mode_without_prompt() {
        let mut state = Bar::new(&Config::parse("").unwrap().general);
        let toggle = Message::Remote(Intent::Toggle);
        assert_eq!(state.update(toggle.clone()), Effect::Show);
        state.update(Message::Edit("? private query".into()));
        assert_eq!(state.update(toggle), Effect::Hide);
        assert_eq!(state.query, "? ");
        assert_eq!(state.update(Message::Blur), Effect::None);
    }
}
