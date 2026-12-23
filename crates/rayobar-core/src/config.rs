//! Overlay user keys onto the shipped TOML before typed decoding. This keeps one
//! source of defaults and makes a misspelled privacy setting a startup error.
use crate::error::Error;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
};

const DEFAULTS: &str = include_str!("../../../config/default.toml");

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub general: General,
    pub search: Search,
    pub metrics: Metrics,
    pub ai: Ai,
    pub web: Web,
    pub exec: Exec,
    pub extensions: Extensions,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct General {
    pub hotkey: String,
    pub start_on_login: bool,
    pub theme: Theme,
    pub hide_on_blur: bool,
    pub renderer: Renderer,
    pub idle_trim_minutes: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Search {
    pub roots: Vec<PathBuf>,
    pub excludes: Vec<PathBuf>,
    pub include_hidden: bool,
    pub content_search_folders: Vec<PathBuf>,
    pub windows_fast_index: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Metrics {
    pub alerts: bool,
    pub thresholds: Thresholds,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Thresholds {
    pub disk: u8,
    pub memory: u8,
    pub cpu_temp: u8,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Ai {
    pub provider: Provider,
    pub base_url: String,
    pub model: String,
    pub privacy_mode: Privacy,
    pub max_proposals_per_minute: u8,
    pub commands_enabled: bool,
    pub web_only: bool,
    pub offline: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Web {
    pub searxng_url: String,
    pub providers: Vec<WebProvider>,
    pub cache_ttl: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Exec {
    pub policy_file: PathBuf,
    pub timeout_s: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Extensions {
    pub list: Vec<PathBuf>,
}

macro_rules! choices {
    ($name:ident { $($variant:ident),+ }) => {
        #[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($variant),+ }
    };
}

choices!(Renderer { Auto, Cpu, Gpu });
choices!(Theme {
    System,
    Dark,
    Light
});
choices!(Provider {
    None,
    OpenaiCompatible,
    LocalInproc
});
choices!(Privacy {
    LocalOnly,
    AskEachTime,
    CloudAllowed
});
choices!(WebProvider {
    Searxng,
    Brave,
    Tavily,
    Duckduckgo
});

fn merge(base: &mut toml::Table, user: toml::Table) {
    for (key, value) in user {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(old)), toml::Value::Table(new)) => merge(old, new),
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

impl Ai {
    pub const GROQ_URL: &str = "https://api.groq.com/openai/v1";
    pub const GROQ_MODEL: &str = "openai/gpt-oss-20b";

    pub fn groq(&self) -> bool {
        self.provider == Provider::OpenaiCompatible
            && self.base_url.trim_end_matches('/') == Self::GROQ_URL
            && self.model == Self::GROQ_MODEL
    }

    pub fn overview_preset(&self) -> bool {
        self.groq() || self.openrouter_free()
    }

    pub const OPENROUTER_URL: &str = "https://openrouter.ai/api/v1";
    pub const FREE_MODEL: &str = "openrouter/free";

    pub fn openrouter_free(&self) -> bool {
        self.provider == Provider::OpenaiCompatible
            && self.base_url.trim_end_matches('/') == Self::OPENROUTER_URL
            && self.model == Self::FREE_MODEL
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self, Error> {
        match fs::read_to_string(path) {
            Ok(s) => Self::parse(&s),
            Err(e) if e.kind() == ErrorKind::NotFound => Self::parse(""),
            Err(e) => Err(Error::Read(path.into(), e)),
        }
    }

    pub fn parse(input: &str) -> Result<Self, Error> {
        let table = |s: &str| {
            toml::from_str::<toml::Table>(s)
                .map_err(|e| Error::Syntax(e.span().map_or(0, |s| s.start)))
        };
        let mut defaults = table(DEFAULTS)?;
        merge(&mut defaults, table(input)?);
        let mut config: Self = defaults
            .try_into()
            .map_err(|e: toml::de::Error| Error::Invalid(e.to_string()))?;
        let g = &mut config.general;
        if g.hotkey == "auto" {
            g.hotkey = if cfg!(windows) {
                "Alt+Space"
            } else {
                "Ctrl+Space"
            }
            .into();
        }
        let ai = &mut config.ai;
        if ai.overview_preset() {
            ai.web_only = true;
        }
        let t = &config.metrics.thresholds;
        let invalid = |message: &str| Err(Error::Invalid(message.into()));
        if g.hotkey.trim().is_empty() {
            return invalid("general.hotkey cannot be empty");
        }
        if !matches!(t.disk, 1..=100) || !matches!(t.memory, 1..=100) || t.cpu_temp == 0 {
            return invalid("metrics.thresholds needs percentages in 1..100 and positive cpu_temp");
        }
        if !(1..=5).contains(&ai.max_proposals_per_minute) {
            return invalid("ai.max_proposals_per_minute must be 1 to 5");
        }
        if ai.web_only && ai.commands_enabled {
            return invalid("Web overviews only requires AI commands to be disabled");
        }
        if ai.provider != Provider::None && ai.model.trim().is_empty() {
            return invalid("ai.model is required for this provider");
        }
        if !["https://", "http://"].iter().any(|scheme| {
            ai.base_url
                .strip_prefix(scheme)
                .is_some_and(|rest| !rest.is_empty() && !rest.starts_with('/'))
        }) || ai.base_url.contains(['@', '?', '#'])
            || ai.base_url.contains(char::is_whitespace)
        {
            return invalid("ai.base_url must be HTTP(S) without credentials or query");
        }
        for base in [&ai.base_url, &config.web.searxng_url] {
            let Ok(u) = url::Url::parse(base) else {
                return invalid("invalid provider URL");
            };
            if !matches!(u.scheme(), "http" | "https")
                || u.host().is_none()
                || u.password().is_some()
                || !u.username().is_empty()
                || u.query().is_some()
                || u.fragment().is_some()
            {
                return invalid("provider URLs must be HTTP(S) without credentials or query");
            }
        }
        if config.exec.timeout_s == 0 || config.exec.policy_file.as_os_str().is_empty() {
            return invalid("exec requires a positive timeout_s and policy_file");
        }
        if config
            .search
            .roots
            .iter()
            .chain(&config.search.content_search_folders)
            .any(|p| !p.is_absolute() && !p.starts_with("~"))
        {
            return invalid("search.roots must be absolute or start with ~");
        }
        Ok(config)
    }
}

impl Config {
    /// Parse the candidate again before an atomic replacement, so the next
    /// resident uses exactly the same validation as a CLI config check.
    pub fn save(&self, path: &Path) -> std::io::Result<Self> {
        use std::io::{Error, Write};
        let encoded = toml::to_string_pretty(self).map_err(Error::other)?;
        let valid = Self::parse(&encoded).map_err(Error::other)?;
        let dir = path.parent().ok_or(ErrorKind::InvalidInput)?;
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(encoded.as_bytes())?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(valid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_by_default() {
        let c = Config::parse("").unwrap();
        assert_eq!(c.ai.privacy_mode, Privacy::LocalOnly);
        assert_eq!(c.ai.provider, Provider::None);
        assert!(!c.ai.commands_enabled);
        assert!(c.web.providers.is_empty());
        assert!(c.extensions.list.is_empty());
        assert!(!c.search.windows_fast_index);
        assert!(c.search.content_search_folders.is_empty());
    }

    #[test]
    fn nested_override_keeps_siblings() {
        let c = Config::parse("[metrics.thresholds]\ndisk=78").unwrap();
        assert_eq!(c.metrics.thresholds.disk, 78);
        assert_eq!(c.metrics.thresholds.memory, 90);
    }

    #[test]
    fn rejects_invalid_overrides() {
        for input in [
            "[ai",
            "[ai]\napi_key='secret'",
            "[ai]\nweb_only=true\ncommands_enabled=true",
            "[ai]\nprivacy_mode='yes'",
            "[exec]\ntimeout_s=0",
            "[ai]\nmax_proposals_per_minute=6",
            "[search]\nroots=['.']",
            "[metrics.thresholds]\ndisk=110",
        ] {
            assert!(Config::parse(input).is_err(), "{input}");
        }
    }
}

#[cfg(test)]
mod save_tests {
    use super::*;
    #[test]
    fn save_validates_before_replacement() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("config.toml");
        let mut c = Config::parse("").unwrap();
        c.ai.offline = true;
        c.save(&file).unwrap();
        c.ai.base_url = "https://example.org?key=fake".into();
        assert!(c.save(&file).is_err());
        assert!(Config::load(&file).unwrap().ai.offline);
        assert!(!fs::read_to_string(&file).unwrap().contains("fake"));
    }
}
