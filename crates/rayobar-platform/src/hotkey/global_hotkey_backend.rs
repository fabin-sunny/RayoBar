//! Keep the registration alive on the thread that will pump the Windows message loop.
use super::{HotKey, global_hotkey};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use rayobar_core::events::Intent;
use tokio::sync::mpsc::Sender;

pub fn register(key: HotKey, tx: Sender<Intent>) -> global_hotkey::Result<GlobalHotKeyManager> {
    let manager = GlobalHotKeyManager::new()?;
    manager.register(key)?;
    GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
        if event.state() == HotKeyState::Pressed && event.id() == key.id {
            let _ = tx.try_send(Intent::Toggle);
        }
    }));
    Ok(manager)
}
