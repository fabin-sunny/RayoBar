//! Report the selected backend without trying to grab another copy of the user's hotkey.
use rayobar_core::{config::Config, paths::Paths};
use rayobar_platform::window::Session;

pub fn print(paths: &Paths, c: &Config, session: Session) {
    println!(
        "RayoBar {} on {} ({session:?})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    );
    println!("Config valid: {}", paths.config.display());
    println!("Hotkey: {} via {}", c.general.hotkey, session.hotkey());
    println!(
        "Window: {}",
        if session.overlay() {
            "layer-shell overlay"
        } else {
            "winit toplevel"
        }
    );
    println!(
        "Renderer: {:?} (compiled: {})",
        c.general.renderer,
        if cfg!(feature = "gpu") {
            "wgpu, tiny-skia"
        } else {
            "tiny-skia"
        }
    );
    println!(
        "Web providers: {:?}\nIndex: unavailable\nGPU sensors: unavailable\nLLM: not probed",
        c.web.providers
    );
}
