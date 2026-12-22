//! First launch and subsequent edits share one draft. Keep write-only API keys
//! outside Config so no serialization path can put them in config.toml.
use crate::{
    Bar, Effect, Message,
    review::{Job, Work},
};
use iced::{
    Element, Fill,
    widget::{button, checkbox, column, row, scrollable, text, text_input},
};
use rayobar_core::config::{Config, Privacy, Provider, Theme, WebProvider};
use std::sync::Arc;
#[derive(Clone, Default)]
pub struct Secret(pub String);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("hidden")
    }
}
#[derive(Clone)]
pub struct Draft {
    pub config: Config,
    pub key: Secret,
    pub folders: String,
    pub first: bool,
    pub found: bool,
    pub busy: bool,
    pub status: String,
}
impl Draft {
    pub fn new(config: Config, first: bool) -> Self {
        let folders = config
            .search
            .roots
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("; ");
        Self {
            config,
            folders,
            key: Secret::default(),
            first,
            found: false,
            busy: false,
            status: String::new(),
        }
    }
}
#[derive(Debug, Clone)]
pub enum Edit {
    Open,
    Close,
    Save,
    Saved(Result<Arc<Config>, String>),
    Found,
    Provider(Provider),
    Model(String),
    Url(String),
    Key(Secret),
    Privacy(Privacy),
    Offline(bool),
    Commands(bool),
    Hotkey(String),
    Folders(String),
    Theme(Theme),
    Login(bool),
    Alerts(bool),
    Web(WebProvider, bool),
}
pub fn update(bar: &mut Bar, event: Edit) -> Effect {
    use Edit::*;
    if matches!(event, Open) {
        return bar.update(Message::Edit("/settings".into()));
    }
    if matches!(event, Close) {
        return bar.update(Message::Edit(String::new()));
    }
    let Some(d) = &mut bar.settings else {
        return Effect::None;
    };
    if bar.query != "/settings" && !matches!(event, Saved(_) | Found) {
        return Effect::None;
    }
    if d.busy && !matches!(event, Saved(_)) {
        return Effect::None;
    }
    let c = &mut d.config;
    match event {
        Found => d.found = true,
        Save => {
            c.search.roots = d
                .folders
                .split(';')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(Into::into)
                .collect();
            let (_, cancel) = tokio::sync::oneshot::channel();
            let job = Job {
                id: bar.flow.id,
                work: Work::Save(Box::new(d.clone())),
                cancel,
            };
            if bar
                .flow
                .jobs
                .as_ref()
                .is_some_and(|tx| tx.send(job).is_ok())
            {
                d.busy = true;
                d.status = "Saving settings…".into();
            } else {
                d.status = "Settings worker unavailable".into()
            }
        }
        Saved(result) => {
            d.busy = false;
            match result {
                Ok(config) => {
                    bar.theme = crate::theme::selected(config.general.theme);
                    *d = Draft::new((*config).clone(), false);
                    d.status = "Saved. Restart for hotkey, folders and alerts.".into()
                }
                Err(e) => d.status = e,
            }
        }
        Provider(v) => c.ai.provider = v,
        Model(v) => c.ai.model = v,
        Url(v) => {
            c.ai.base_url = v;
            d.key = Secret::default()
        }
        Key(v) => d.key = v,
        Privacy(v) => c.ai.privacy_mode = v,
        Offline(v) => c.ai.offline = v,
        Commands(v) => c.ai.commands_enabled = v,
        Hotkey(v) => c.general.hotkey = v,
        Folders(v) => d.folders = v,
        Theme(v) => c.general.theme = v,
        Login(v) => c.general.start_on_login = v,
        Alerts(v) => c.metrics.alerts = v,
        Web(provider, on) => {
            c.web.providers.retain(|k| *k != provider);
            if on {
                c.web.providers.push(provider)
            }
        }
        Open | Close => (),
    }
    Effect::None
}
fn pick(label: &'static str, active: bool, event: Edit) -> Element<'static, Message> {
    button(text(label).size(14))
        .padding([6, 12])
        .style(if active {
            crate::glass::selection
        } else {
            button::text
        })
        .on_press(Message::Prefs(event))
        .into()
}
pub fn view(d: &Draft) -> Element<'_, Message> {
    let c = &d.config;
    let a = &c.ai;
    let msg = Message::Prefs;
    let mut form = column![
        text(if d.first {
            "Welcome to RayoBar"
        } else {
            "Preferences"
        })
        .size(22),
        text("Shortcut and indexed folders").size(15),
        row![
            text_input("Hotkey", &c.general.hotkey)
                .on_input(|s| Message::Prefs(Edit::Hotkey(s)))
                .width(155)
                .padding(8),
            text_input("Folders separated by ;", &d.folders)
                .on_input(|s| Message::Prefs(Edit::Folders(s)))
                .padding(8)
        ]
        .spacing(10),
        text("Appearance").size(15),
        row![
            pick(
                "System",
                c.general.theme == Theme::System,
                Edit::Theme(Theme::System)
            ),
            pick(
                "Light",
                c.general.theme == Theme::Light,
                Edit::Theme(Theme::Light)
            ),
            pick(
                "Dark",
                c.general.theme == Theme::Dark,
                Edit::Theme(Theme::Dark)
            )
        ]
        .spacing(6),
        text(if d.found {
            "AI provider   ·   Local Ollama endpoint detected"
        } else {
            "AI provider"
        })
        .size(15),
        row![
            pick(
                "None",
                a.provider == Provider::None,
                Edit::Provider(Provider::None)
            ),
            pick(
                "OpenAI compatible / Ollama",
                a.provider == Provider::OpenaiCompatible,
                Edit::Provider(Provider::OpenaiCompatible)
            ),
            pick(
                "Local GGUF",
                a.provider == Provider::LocalInproc,
                Edit::Provider(Provider::LocalInproc)
            )
        ]
        .spacing(6)
    ]
    .spacing(10);
    if a.provider != Provider::None {
        if a.provider == Provider::OpenaiCompatible {
            form = form
                .push(
                    text_input("Server URL", &a.base_url)
                        .padding(8)
                        .on_input(|s| Message::Prefs(Edit::Url(s))),
                )
                .push(
                    text_input("New API key · leave empty to keep stored key", &d.key.0)
                        .secure(true)
                        .padding(8)
                        .on_input(|s| Message::Prefs(Edit::Key(Secret(s)))),
                );
        }
        form = form.push(
            text_input("Installed model name or absolute GGUF path", &a.model)
                .padding(8)
                .on_input(|s| Message::Prefs(Edit::Model(s))),
        );
    }
    let mut providers = row![].spacing(12);
    for (k, name) in [
        (WebProvider::Searxng, "SearXNG"),
        (WebProvider::Brave, "Brave"),
        (WebProvider::Tavily, "Tavily"),
        (WebProvider::Duckduckgo, "DuckDuckGo"),
    ] {
        providers = providers.push(
            checkbox(c.web.providers.contains(&k))
                .label(name)
                .text_size(14)
                .on_toggle(move |v| Message::Prefs(Edit::Web(k, v))),
        );
    }
    form = form
        .push(text("Privacy   ·   Review every cloud payload").size(15))
        .push(
            row![
                pick(
                    "Local only",
                    a.privacy_mode == Privacy::LocalOnly,
                    Edit::Privacy(Privacy::LocalOnly)
                ),
                pick(
                    "Ask each time",
                    a.privacy_mode == Privacy::AskEachTime,
                    Edit::Privacy(Privacy::AskEachTime)
                ),
                pick(
                    "Cloud allowed",
                    a.privacy_mode == Privacy::CloudAllowed,
                    Edit::Privacy(Privacy::CloudAllowed)
                )
            ]
            .spacing(6),
        )
        .push(
            checkbox(a.offline)
                .label("Offline · block all provider requests")
                .on_toggle(|b| Message::Prefs(Edit::Offline(b))),
        )
        .push(
            checkbox(a.commands_enabled)
                .label("AI commands · require approval for every step")
                .on_toggle(|b| Message::Prefs(Edit::Commands(b))),
        )
        .push(text("Web search   ·   Enable in order of preference").size(15))
        .push(providers)
        .push(
            checkbox(c.general.start_on_login)
                .label("Start hidden at login")
                .on_toggle(|b| Message::Prefs(Edit::Login(b))),
        )
        .push(
            checkbox(c.metrics.alerts)
                .label("Notify me of disk, memory and temperature alerts")
                .on_toggle(|b| Message::Prefs(Edit::Alerts(b))),
        );
    column![
        scrollable(form.width(Fill)).height(Fill),
        text(&d.status).size(14),
        row![
            button("Back")
                .style(button::secondary)
                .on_press(msg(Edit::Close)),
            button("Save preferences").on_press_maybe((!d.busy).then(|| msg(Edit::Save)))
        ]
        .spacing(10)
    ]
    .height(420)
    .spacing(9)
    .into()
}
