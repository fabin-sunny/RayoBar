//! First launch and subsequent edits share one draft. Keep write-only API keys
//! outside Config so no serialization path can put them in config.toml.
use crate::{
    Bar, Effect, Message, glass,
    review::{Job, Work},
};
use iced::{
    Element, Fill,
    widget::{button, checkbox, column, container, row, scrollable, text, text_input},
};
use rayobar_core::config::{Ai, Config, Privacy, Provider, Theme, WebProvider};
use std::sync::Arc;
#[derive(Clone, Default)]
pub struct Secret(pub String);
impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("hidden")
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    General,
    Ai,
    Web,
}
#[derive(Clone)]
pub struct Draft {
    section: Section,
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
            section: Section::General,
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
    Section(Section),
    Open,
    OpenWeb,
    Close,
    Save,
    Saved(Result<Arc<Config>, String>),
    Found,
    Provider(Provider),
    OpenRouter,
    Groq,
    WebOnly(bool),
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
    if matches!(event, OpenWeb) {
        bar.update(Message::Edit("/settings".into()));
        return update(bar, Edit::Section(crate::settings::Section::Web));
    }
    if matches!(event, Open) {
        return bar.update(Message::Edit("/settings".into()));
    }
    if matches!(event, Close) {
        bar.update(Message::Edit(String::new()));
        return Effect::Focus;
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
    let previous_scope = c.ai.web_only;
    match event {
        Found => d.found = true,
        Section(s) => {
            d.section = s;
            d.status.clear();
        }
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
                    let section = d.section;
                    *d = Draft::new((*config).clone(), false);
                    d.section = section;
                    d.status = "Saved. Restart for shortcut, folder or alert changes.".into();
                    bar.apply_theme(config.general.theme);
                    return Effect::None;
                }
                Err(e) => d.status = e,
            }
        }
        OpenRouter if c.ai.openrouter_free() => (),
        Groq if c.ai.groq() => (),
        OpenRouter | Groq => {
            let groq = matches!(event, Groq);
            let direct =
                c.ai.web_only && c.ai.privacy_mode == rayobar_core::config::Privacy::CloudAllowed;
            d.key = Secret::default();
            c.ai.provider = rayobar_core::config::Provider::OpenaiCompatible;
            c.ai.base_url = if groq {
                Ai::GROQ_URL
            } else {
                Ai::OPENROUTER_URL
            }
            .into();
            c.ai.model = if groq { Ai::GROQ_MODEL } else { Ai::FREE_MODEL }.into();
            c.ai.web_only = true;
            c.ai.commands_enabled = false;
            if !direct {
                c.ai.privacy_mode = rayobar_core::config::Privacy::AskEachTime;
            }
            if c.web.providers.is_empty() {
                c.web.providers.push(WebProvider::Duckduckgo);
            }
            d.status = if c.ai.offline {
                "Offline is on. Turn it off below to use web search."
            } else if groq {
                "Enter your Groq key and save. Your OpenRouter key stays separate."
            } else {
                "Enter your OpenRouter key, then save. Use ? to search."
            }
            .into();
        }
        Provider(v) => {
            if c.ai.provider != v || c.ai.overview_preset() {
                d.key = Secret::default();
                d.status.clear();
                if c.ai.overview_preset() {
                    c.ai.base_url = "http://localhost:11434/v1".into();
                    c.ai.model.clear();
                }
                if v == rayobar_core::config::Provider::LocalInproc
                    || c.ai.provider == rayobar_core::config::Provider::LocalInproc
                {
                    c.ai.model.clear();
                }
                c.ai.provider = v;
            }
        }
        WebOnly(v) => c.ai.web_only = v,
        Model(v) => c.ai.model = v,
        Url(v) => {
            c.ai.base_url = v;
            d.key = Secret::default();
        }
        Key(v) => d.key = v,
        Privacy(v) => c.ai.privacy_mode = v,
        Offline(v) => c.ai.offline = v,
        Commands(v) => c.ai.commands_enabled = v && !c.ai.web_only,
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
        Open | OpenWeb | Close => (),
    }
    // A custom URL/model can also match the preset. Keep the visible controls
    // in sync with the enforced scope even before Save.
    let ai = &mut d.config.ai;
    ai.web_only |= ai.overview_preset();
    if ai.web_only {
        ai.commands_enabled = false;
    }
    if ai.web_only != previous_scope {
        d.key = Secret::default();
    }
    Effect::None
}
fn pick(label: &'static str, active: bool, event: Edit) -> Element<'static, Message> {
    button(text(label).size(13).font(glass::MEDIUM))
        .padding([7, 12])
        .style(if active { glass::tab } else { glass::flat })
        .on_press(Message::Prefs(event))
        .into()
}

fn label(value: &str) -> iced::widget::Text<'_> {
    text(value).size(13).font(glass::MEDIUM)
}

fn help(value: &str) -> iced::widget::Text<'_> {
    text(value).size(12).style(glass::secondary)
}

fn input<'a>(
    hint: &str,
    value: &str,
    edit: impl Fn(String) -> Edit + 'a,
) -> iced::widget::TextInput<'a, Message> {
    text_input(hint, value)
        .size(14)
        .padding([8, 11])
        .style(glass::field)
        .on_input(move |s| Message::Prefs(edit(s)))
}

fn check<'a>(name: &'a str, value: bool, edit: impl Fn(bool) -> Edit + 'a) -> Element<'a, Message> {
    checkbox(value)
        .label(name)
        .size(16)
        .text_size(14)
        .spacing(9)
        .on_toggle(move |v| Message::Prefs(edit(v)))
        .into()
}

fn general(d: &Draft) -> Element<'_, Message> {
    let g = &d.config.general;
    column![
        row![
            label("Appearance").width(Fill),
            pick(
                "System",
                g.theme == Theme::System,
                Edit::Theme(Theme::System)
            ),
            pick("Light", g.theme == Theme::Light, Edit::Theme(Theme::Light)),
            pick("Horizon", g.theme == Theme::Dark, Edit::Theme(Theme::Dark))
        ]
        .align_y(iced::Center)
        .spacing(5),
        column![
            label("Launcher shortcut"),
            input("Ctrl+Space", &g.hotkey, Edit::Hotkey),
            help("On GNOME, change custom shortcuts in Keyboard settings.")
        ]
        .spacing(6),
        column![
            label("Folders to search"),
            input("Home or absolute paths", &d.folders, Edit::Folders),
            help("Separate paths with a semicolon. Leave blank to search apps only.")
        ]
        .spacing(6),
        check("Start hidden at login", g.start_on_login, Edit::Login),
        check(
            "Show disk, memory and temperature alerts",
            d.config.metrics.alerts,
            Edit::Alerts
        ),
    ]
    .spacing(16)
    .into()
}

fn ai(d: &Draft) -> Element<'_, Message> {
    let a = &d.config.ai;
    let preset = a.overview_preset();
    let mut form = column![
        label("AI provider"),
        row![
            pick(
                "Off",
                a.provider == Provider::None,
                Edit::Provider(Provider::None)
            ),
            pick("Groq", a.groq(), Edit::Groq),
            pick("OpenRouter Free", a.openrouter_free(), Edit::OpenRouter),
            pick(
                "OpenAI compatible",
                a.provider == Provider::OpenaiCompatible && !preset,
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
    .spacing(12);
    if a.provider == Provider::None {
        form = form.push(help(if d.found {
            "Ollama detected. Choose OpenAI compatible to use it."
        } else {
            "Choose a provider for AI answers. Local search and metrics work without one."
        }));
    } else {
        if a.provider == Provider::OpenaiCompatible {
            if !preset {
                form = form.push(
                    column![
                        label("Server URL"),
                        input("https://…", &a.base_url, Edit::Url)
                    ]
                    .spacing(6),
                );
            }
            form = form.push(
                column![
                    label("API key"),
                    input("Leave blank to keep your saved key", &d.key.0, |s| {
                        Edit::Key(Secret(s))
                    })
                    .secure(true),
                    help("Keys are stored in the system keyring for this server and access level.")
                ]
                .spacing(6),
            );
        }
        if preset {
            let blocked = a.offline
                || a.privacy_mode == Privacy::LocalOnly
                || d.config.web.providers.is_empty();
            let scope = column![
                label("Web overviews only").style(glass::accent),
                text(if a.groq() {
                    "Groq · GPT-OSS 20B receives your question and numbered search snippets."
                } else {
                    "OpenRouter receives your question and numbered titles and snippets."
                })
                .size(13),
                help("No local files, settings, system readings or commands.")
            ]
            .spacing(6);
            let tip = if blocked {
                text("Web access is off. Check Web & privacy before searching.").style(glass::note)
            } else if a.groq() {
                text("For zero retention, enable Zero Data Retention in Groq Data Controls.")
                    .style(glass::secondary)
            } else {
                text("Type ? followed by your question, then press Enter.").style(glass::secondary)
            };
            form = form
                .push(container(scope).padding(13).width(Fill).style(glass::card))
                .push(tip.size(13));
        } else {
            let name = if a.provider == Provider::LocalInproc {
                "GGUF path"
            } else {
                "Model"
            };
            let model = column![
                label(name),
                input("Model name or absolute GGUF path", &a.model, Edit::Model)
            ]
            .spacing(6);
            form=form.push(model)
                .push(check("Web overviews only",a.web_only,Edit::WebOnly))
                .push(help("Blocks system explanations and commands. Changing access requires a separate key."));
        }
    }
    if !a.web_only {
        form = form.push(check(
            "Allow command proposals with step-by-step approval",
            a.commands_enabled,
            Edit::Commands,
        ));
    }
    form.into()
}

fn web(d: &Draft) -> Element<'_, Message> {
    let a = &d.config.ai;
    let providers = &d.config.web.providers;
    let mut list = column![].spacing(12);
    for (kind, name, info) in [
        (
            WebProvider::Duckduckgo,
            "DuckDuckGo",
            "No search key needed",
        ),
        (
            WebProvider::Searxng,
            "SearXNG",
            "Requires a configured server",
        ),
        (WebProvider::Brave, "Brave", "Requires a Brave API key"),
        (WebProvider::Tavily, "Tavily", "Requires a Tavily API key"),
    ] {
        let position = providers.iter().position(|v| *v == kind);
        list = list.push(
            row![
                container(check(name, position.is_some(), move |v| Edit::Web(kind, v))).width(175),
                help(info).width(Fill),
                text(position.map_or(String::new(), |i| format!("#{}", i + 1)))
                    .size(13)
                    .style(glass::accent)
            ]
            .align_y(iced::Center),
        );
    }
    let direct = a.web_only && a.privacy_mode == Privacy::CloudAllowed;
    let explanation = if a.offline {
        "Offline blocks all provider requests, including local servers."
    } else if a.privacy_mode == Privacy::LocalOnly {
        "Local only blocks internet search and cloud AI."
    } else if providers.is_empty() {
        "Choose a search provider below to enable web results."
    } else if direct {
        "Enter sends your ? search and requests an AI overview without extra prompts."
    } else {
        "Review each search and AI request separately before sending."
    };
    column![
        column![
            label("Network access"),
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
                    if a.web_only {
                        "Send on Enter"
                    } else {
                        "Cloud allowed"
                    },
                    a.privacy_mode == Privacy::CloudAllowed,
                    Edit::Privacy(Privacy::CloudAllowed)
                ),
            ]
            .spacing(5),
            help(explanation)
        ]
        .spacing(8),
        check("Offline mode", a.offline, Edit::Offline),
        column![
            label("Search providers"),
            help(if direct {
                "Search tries selected providers in order until one returns results."
            } else {
                "Select in order of preference. Each fallback asks for permission."
            })
        ]
        .spacing(4),
        list,
    ]
    .spacing(16)
    .into()
}

pub fn header(d: &Draft) -> Element<'_, Message> {
    let mut tabs = row![
        text(if d.first {
            "RayoBar settings"
        } else {
            "Settings"
        })
        .size(18)
        .font(glass::MEDIUM)
        .width(Fill)
    ]
    .align_y(iced::Center)
    .spacing(4);
    for (section, name) in [
        (Section::General, "General"),
        (Section::Ai, "AI provider"),
        (Section::Web, "Web & privacy"),
    ] {
        tabs = tabs.push(pick(name, d.section == section, Edit::Section(section)));
    }
    tabs.into()
}

pub fn view(d: &Draft) -> Element<'_, Message> {
    let form = match d.section {
        Section::General => general(d),
        Section::Ai => ai(d),
        Section::Web => web(d),
    };
    column![
        scrollable(
            container(form)
                .width(Fill)
                .padding(iced::Padding::from([8, 4]).right(16))
        )
        .height(Fill),
        row![
            help(&d.status).width(Fill),
            glass::action("Back")
                .style(glass::quiet)
                .on_press(Message::Prefs(Edit::Close)),
            glass::action("Save changes")
                .on_press_maybe((!d.busy).then_some(Message::Prefs(Edit::Save)))
        ]
        .align_y(iced::Center)
        .spacing(8)
    ]
    .height(420)
    .spacing(8)
    .padding(iced::Padding::default().bottom(6))
    .into()
}

#[test]
fn preset_restricts_an_existing_draft_and_clears_pending_secrets() {
    let config = Config::parse("[ai]\ncommands_enabled=true\noffline=true").unwrap();
    let mut bar = Bar::new(&config.general);
    bar.settings = Some(Draft::new(config, false));
    update(&mut bar, Edit::Open);
    update(&mut bar, Edit::Key(Secret("old-key".into())));
    update(&mut bar, Edit::OpenRouter);
    update(&mut bar, Edit::Commands(true));
    update(&mut bar, Edit::WebOnly(false));
    let draft = bar.settings.as_ref().unwrap();
    let ai = &draft.config.ai;
    assert!(ai.openrouter_free() && ai.web_only && !ai.commands_enabled);
    assert!(ai.offline);
    assert_eq!(ai.privacy_mode, Privacy::AskEachTime);
    assert_eq!(draft.config.web.providers, [WebProvider::Duckduckgo]);
    assert!(draft.key.0.is_empty());
    update(&mut bar, Edit::Key(Secret("new-key".into())));
    update(&mut bar, Edit::Provider(Provider::OpenaiCompatible));
    let draft = bar.settings.as_ref().unwrap();
    assert!(draft.key.0.is_empty());
    assert!(draft.config.ai.web_only);
    assert!(!draft.config.ai.openrouter_free());
}

#[test]
fn switching_to_groq_keeps_direct_web_but_never_carries_a_key() {
    let config = Config::parse("[ai]\nweb_only=true\nprivacy_mode='cloud_allowed'").unwrap();
    let mut bar = Bar::new(&config.general);
    bar.settings = Some(Draft::new(config, false));
    for edit in [
        Edit::Open,
        Edit::OpenRouter,
        Edit::Key(Secret("old".into())),
        Edit::Groq,
        Edit::WebOnly(false),
        Edit::Commands(true),
    ] {
        update(&mut bar, edit);
    }
    let d = bar.settings.as_ref().unwrap();
    assert!(d.key.0.is_empty());
    assert!(d.config.ai.groq() && d.config.ai.web_only && !d.config.ai.commands_enabled);
    assert_eq!(d.config.ai.privacy_mode, Privacy::CloudAllowed);
}
