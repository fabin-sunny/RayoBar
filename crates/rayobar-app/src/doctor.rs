//! Diagnostics must never contact providers or dump the configuration and its private paths.
use rayobar_core::{config::Config, paths::Paths};

pub fn print(paths: &Paths, config: Option<&Config>) {
    println!(
        "RayoBar {} on {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    );
    println!("Config file: {}", paths.config.display());
    if let Some(c) = config {
        println!(
            "Config valid\nHotkey: {}\nRenderer: {:?}\nWeb providers: {:?}",
            c.general.hotkey, c.general.renderer, c.web.providers
        );
    } else {
        println!("Config invalid");
    }
    println!("Window, index, GPU and LLM probes unavailable in this build");
}
