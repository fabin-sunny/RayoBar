//! Enumerate applications separately from files. Only trusted desktop roots yield launch targets.
use std::path::PathBuf;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Application {
    pub name: String,
    pub target: PathBuf,
    pub icon: Option<String>,
    pub exec: Option<String>,
}
#[cfg(target_os = "linux")]
mod linux_desktop;
#[cfg(target_os = "linux")]
pub use linux_desktop::discover;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::discover;
