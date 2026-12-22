//! The same view and navigation state serve a desktop window and a compositor overlay.
mod app;
mod glass;
mod keymap;
#[path = "views/launcher.rs"]
mod launcher;
mod message;
pub use app::{Bar, Effect};
pub use keymap::subscription;
pub use launcher::{style, view};
pub use message::{Action, Message};
#[path = "views/metrics.rs"]
mod metrics;
#[path = "views/results.rs"]
mod results;
#[path = "views/command_review.rs"]
pub mod review;
#[path = "views/settings.rs"]
pub mod settings;
#[path = "widgets/sparkline.rs"]
mod sparkline;
mod theme;
