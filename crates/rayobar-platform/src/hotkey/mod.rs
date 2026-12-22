//! Desktop hotkeys emit only toggle intents. A failed grab must leave IPC usable.
#[cfg(windows)]
use ::global_hotkey;
#[cfg(target_os = "linux")]
use x11_hotkey as global_hotkey;
mod global_hotkey_backend;
pub use global_hotkey_backend::register;
#[cfg(target_os = "linux")]
pub mod portal_backend;
pub use global_hotkey::hotkey::HotKey;

/// Test a different shortcut without replacing the live registration.
/// Wayland shortcuts are resolved by the compositor at the next portal dialog.
pub fn available(key: HotKey) -> bool {
    if crate::window::Session::detect() == crate::window::Session::Wayland {
        return true;
    }
    let Ok(manager) = global_hotkey::GlobalHotKeyManager::new() else {
        return false;
    };
    if manager.register(key).is_err() {
        return false;
    }
    let _ = manager.unregister(key);
    true
}
