//! Desktop hotkeys emit only toggle intents. A failed grab must leave IPC usable.
mod global_hotkey_backend;
pub use global_hotkey_backend::register;
#[cfg(target_os = "linux")]
pub mod portal_backend;
pub use global_hotkey::hotkey::HotKey;
