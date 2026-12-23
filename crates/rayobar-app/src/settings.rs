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
// A key saved for summaries must never be picked up by the tool-enabled modes,
// even if the user switches to a different model on the very same server.
fn account(ai: &Ai) -> String {
    if ai.web_only {
        format!("web-only:{}", ai.base_url.trim_end_matches('/'))
    } else {
        ai.base_url.clone()
    }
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
        let secret = d.key.0.trim();
        if secret.is_empty() || secret.contains(char::is_whitespace) {
            return Err("Check the API key for spaces or line breaks".into());
        }
        if c.ai.groq() && secret.starts_with("sk-or-") {
            return Err("Use a Groq key, not an OpenRouter key".into());
        }
        secrets::save(&account(&c.ai), secret)?;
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
        keys.ai = if ai.web_only {
            // Never forward a generic environment key to a new summarizer.
            secrets::stored(&account(&ai))
        } else {
            secrets::get(&account(&ai), "RAYOBAR_API_KEY")
        };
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

#[test]
fn web_key_is_separate_from_tools_on_same_endpoint() {
    let mut ai = Config::parse("").unwrap().ai;
    let regular = account(&ai);
    ai.web_only = true;
    assert_ne!(regular, account(&ai));
    let restricted = account(&ai);
    ai.base_url = "https://example.org".into();
    assert_ne!(restricted, account(&ai));
}
