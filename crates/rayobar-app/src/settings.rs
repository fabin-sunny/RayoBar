//! Save validated preferences off the UI thread. OS keys are never passed into
//! TOML. Changes to resident resources require a new process.
use rayobar_core::config::{Ai, Config, Privacy, Provider, WebProvider};
use rayobar_platform::{autostart, hotkey, secrets};
use rayobar_ui::settings::Draft;
use std::path::Path;
pub fn validate(c: &Config) -> Result<(), String> {
    if c.ai.provider == Provider::LocalInproc {
        if !cfg!(feature = "local-inproc") {
            return Err("Local GGUF requires the local-inproc build".into());
        }
        let p = Path::new(&c.ai.model);
        if !p.is_absolute() || !p.is_file() {
            return Err("Choose an existing absolute GGUF file path".into());
        }
    }
    Ok(())
}
pub fn save(d: Draft, path: &Path, shortcut: &str, login: bool) -> Result<Config, String> {
    let c = d.config;
    let key = c.general.hotkey.parse().map_err(|_| "Invalid shortcut")?;
    if c.general.hotkey != shortcut && !hotkey::available(key) {
        return Err("Shortcut unavailable. Try a different combination.".into());
    }
    validate(&c)?;
    let c = Config::parse(&toml::to_string(&c).map_err(|_| "Cannot encode settings")?)
        .map_err(|e| e.to_string())?;
    if c.ai.provider == Provider::OpenaiCompatible && !d.key.0.is_empty() {
        secrets::save(&c.ai.base_url, &d.key.0)?;
    }
    if login != c.general.start_on_login {
        autostart::configure(c.general.start_on_login).map_err(|_| "Cannot change login entry")?
    }
    c.save(path)
        .map_err(|_| "Could not save configuration".into())
}
#[derive(Default)]
pub struct Keys {
    pub ai: Option<String>,
    pub brave: Option<String>,
    pub tavily: Option<String>,
}
pub fn keys(ai: Ai, providers: Vec<WebProvider>) -> Keys {
    let mut keys = Keys::default();
    if ai.offline {
        return keys;
    }
    if ai.provider == Provider::OpenaiCompatible {
        keys.ai = secrets::get(&ai.base_url, "RAYOBAR_API_KEY");
    }
    if ai.privacy_mode != Privacy::LocalOnly {
        if providers.contains(&WebProvider::Brave) {
            keys.brave = secrets::get("brave", "RAYOBAR_BRAVE_KEY")
        }
        if providers.contains(&WebProvider::Tavily) {
            keys.tavily = secrets::get("tavily", "RAYOBAR_TAVILY_KEY")
        }
    }
    keys
}
