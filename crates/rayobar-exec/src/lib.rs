//! User-selected desktop actions have fixed verbs and argument boundaries. Keep them
//! separate from the shell runner so a search query is never treated as a program.
pub mod desktop;
