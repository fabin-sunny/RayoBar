//! Pick the surface before starting the event loop. A Wayland toplevel cannot be hidden by winit.
mod detect;
pub use detect::*;
#[cfg(all(target_os = "linux", feature = "wayland-layershell"))]
mod layershell_mode;
pub mod winit_mode;
