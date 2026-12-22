//! Listen even to keys the text input captured so Escape always reaches the resident.
use crate::{Action, Message};
use iced::{
    Event, Subscription, event,
    keyboard::{self, Key, key::Named},
    window,
};
use rayobar_core::events::{Intent, Mode};

pub fn subscription() -> Subscription<Message> {
    let input = event::listen_with(|event, _, _| match event {
        Event::Window(window::Event::Unfocused) => Some(Message::Blur),
        Event::Window(window::Event::CloseRequested) => Some(Message::Hide),
        Event::Window(window::Event::Focused | window::Event::Opened { .. }) => {
            Some(Message::Focus)
        }
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key.as_ref() {
            Key::Named(Named::ArrowDown) => Some(Message::Move(true)),
            Key::Named(Named::ArrowUp) => Some(Message::Move(false)),
            Key::Named(Named::Enter) => Some(Message::Activate(if modifiers.control() {
                Action::Reveal
            } else if modifiers.shift() {
                Action::Terminal
            } else {
                Action::Open
            })),
            Key::Character(",") if modifiers.control() => {
                Some(Message::Prefs(crate::settings::Edit::Open))
            }
            Key::Character("c" | "C") if modifiers.control() && modifiers.shift() => {
                Some(Message::Activate(Action::Copy))
            }
            Key::Named(Named::Escape) => Some(Message::Hide),
            Key::Named(Named::Tab) => Some(Message::Cycle(modifiers.shift())),
            Key::Character(s) if modifiers.control() => {
                let mode = match s {
                    "1" => Mode::Search,
                    "2" => Mode::Command,
                    "3" => Mode::Web,
                    "4" | "m" | "M" => Mode::Metrics,
                    _ => return None,
                };
                Some(Message::Remote(Intent::Show(Some(mode))))
            }
            _ => None,
        },
        _ => None,
    });
    Subscription::batch([
        input,
        iced::system::theme_changes().map(Message::SystemTheme),
    ])
}
