//! Desktop-specific APIs live together so a missing integration can degrade to CLI control.
pub mod hotkey;
pub mod ipc;
pub mod single_instance;
pub mod window;
