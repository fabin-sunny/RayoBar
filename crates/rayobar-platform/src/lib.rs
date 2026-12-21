//! Desktop-specific APIs live together so a missing integration can degrade to CLI control.
pub mod apps;
pub mod files;
#[cfg(feature = "desktop")]
pub mod hotkey;
pub mod ipc;
pub mod sensors;
pub mod single_instance;
#[cfg(feature = "desktop")]
pub mod window;
