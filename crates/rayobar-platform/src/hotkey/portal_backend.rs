//! Reuse a compositor grant if possible. Only the portal may authorize a Wayland shortcut.
use super::HotKey;
use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use iced::futures::StreamExt;
use rayobar_core::events::Intent;
use tokio::sync::mpsc::Sender;

fn trigger(key: HotKey) -> String {
    let raw = key.into_string();
    let (mods, key) = raw.rsplit_once('+').unwrap_or(("", &raw));
    let key = match key {
        "Space" => "space".into(),
        "Enter" => "Return".into(),
        k if k.starts_with("Key") => k[3..].to_lowercase(),
        k if k.starts_with("Digit") => k[5..].to_owned(),
        k => k.to_owned(),
    };
    if mods.is_empty() {
        key
    } else {
        format!(
            "{}+{key}",
            mods.to_uppercase()
                .replace("CONTROL", "CTRL")
                .replace("META", "LOGO")
        )
    }
}

pub async fn listen(key: HotKey, tx: Sender<Intent>) -> Result<(), ashpd::Error> {
    const ID: &str = "rayobar-toggle";
    let portal = GlobalShortcuts::new().await?;
    let session = portal.create_session(Default::default()).await?;
    let mut events = portal.receive_activated().await?;
    let existing = portal
        .list_shortcuts(&session, Default::default())
        .await?
        .response()?;
    if !existing.shortcuts().iter().any(|s| s.id() == ID) {
        let trigger = trigger(key);
        let binding = NewShortcut::new(ID, "Toggle RayoBar").preferred_trigger(trigger.as_str());
        let result = portal
            .bind_shortcuts(&session, &[binding], None, Default::default())
            .await?
            .response()?;
        if !result.shortcuts().iter().any(|s| s.id() == ID) {
            return Err(std::io::Error::other("shortcut not granted").into());
        }
    }
    while let Some(event) = events.next().await {
        if event.shortcut_id() == ID && tx.send(Intent::Toggle).await.is_err() {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portal_keys() {
        assert_eq!(trigger("Ctrl+Space".parse().unwrap()), "CTRL+space");
        assert_eq!(trigger("Alt+K".parse().unwrap()), "ALT+k");
    }
}
