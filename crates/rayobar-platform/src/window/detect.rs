//! Prefer the live Wayland display over stale session metadata, including under XWayland.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Session {
    Windows,
    X11,
    Wayland,
    Headless,
}

impl Session {
    pub fn detect() -> Self {
        if cfg!(windows) {
            return Self::Windows;
        }
        if std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var("XDG_SESSION_TYPE").as_deref() == Ok("wayland")
        {
            return Self::Wayland;
        }
        if std::env::var_os("DISPLAY").is_some() {
            Self::X11
        } else {
            Self::Headless
        }
    }

    pub fn overlay(self) -> bool {
        #[cfg(all(target_os = "linux", feature = "wayland-layershell"))]
        if self == Self::Wayland {
            return super::layershell_mode::supported();
        }
        false
    }

    pub fn hotkey(self) -> &'static str {
        match self {
            Self::Wayland => "XDG GlobalShortcuts (native Wayland session)",
            Self::X11 => "global-hotkey (X11 key grab)",
            Self::Windows => "global-hotkey (Windows message loop)",
            Self::Headless => "unavailable (no display)",
        }
    }
}
