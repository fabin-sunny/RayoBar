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

impl Session {
    /// GNOME controls the location of native toplevels. A local XWayland
    /// popup can position itself while the portal still owns the shortcut.
    pub fn centered_xwayland(self) -> bool {
        #[cfg(target_os = "linux")]
        {
            use std::env;
            self == Self::Wayland
                && env::var_os("RAYOBAR_NATIVE_WAYLAND").is_none()
                && env::var_os("WAYLAND_SOCKET").is_none()
                && env::var("XDG_CURRENT_DESKTOP")
                    .is_ok_and(|s| s.split(':').any(|d| d.eq_ignore_ascii_case("gnome")))
                && env::var("DISPLAY").is_ok_and(|d| d.starts_with(':'))
                && x11rb::connect(None).is_ok()
        }
        #[cfg(not(target_os = "linux"))]
        false
    }

    /// Select the window backend once during single-threaded startup.
    /// Do not change the session chosen for hotkeys or the user's desktop.
    pub fn prepare_toplevel(self) -> bool {
        if self != Self::Wayland {
            return false;
        }
        #[cfg(target_os = "linux")]
        if self.centered_xwayland()
            && std::fs::read_dir("/proc/self/task").is_ok_and(|tasks| tasks.count() == 1)
        {
            // SAFETY: Called in main before any workers, logger or portal
            // start. No other thread can be accessing the environment.
            unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
            return false;
        }
        true
    }
}
