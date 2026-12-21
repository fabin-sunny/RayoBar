//! Keep input events distinct from remote requests so later approval can require real input.
use rayobar_core::events::Intent;
#[derive(Debug, Clone)]
pub enum Message {
    Remote(Intent),
    Edit(String),
    Hide,
    Blur,
    Focus,
    Cycle(bool),
}
