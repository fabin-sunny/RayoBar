//! Keep the public socket vocabulary finite. It can navigate, never submit input or approve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Search,
    Command,
    Web,
    Metrics,
    Explain,
}

impl Mode {
    pub fn prefix(self) -> &'static str {
        match self {
            Self::Search => "",
            Self::Command => "> ",
            Self::Web => "? ",
            Self::Metrics => "/sys",
            Self::Explain => "/explain ",
        }
    }
    pub fn detect(query: &str) -> Self {
        match query {
            "/sys" => Self::Metrics,
            s if s.starts_with("/explain ") => Self::Explain,
            s if s.starts_with('>') => Self::Command,
            s if s.starts_with('?') => Self::Web,
            _ => Self::Search,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Show(Option<Mode>),
    Toggle,
    Quit,
}
