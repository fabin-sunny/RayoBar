//! Listen even to keys the text input captured so Escape always reaches the resident.
use crate::Message;
use iced::{
    Event, Subscription, event,
    keyboard::{self, Key, key::Named},
    window,
};
use rayobar_core::events::{Intent, Mode};

pub fn subscription() -> Subscription<Message> {
    event::listen_with(|event, _, _| match event {
        Event::Window(window::Event::Unfocused) => Some(Message::Blur),
        Event::Window(window::Event::CloseRequested) => Some(Message::Hide),
        Event::Window(window::Event::Focused | window::Event::Opened { .. }) => {
            Some(Message::Focus)
        }
        Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => match key.as_ref() {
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
    })
}
