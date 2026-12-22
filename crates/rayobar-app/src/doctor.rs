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
        } else if session.centered_xwayland() {
            "XWayland popup (centered)"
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
    let bytes = paths
        .cache
        .join("names.idx")
        .metadata()
        .map_or(0, |m| m.len());
    println!(
        "Index: sorted filenames, {bytes} bytes, {} root(s)",
        c.search.roots.len()
    );
    println!("Cache: {}", paths.cache.display());
    println!(
        "Content feature: {} ({} folders), NTFS snapshot enabled: {}",
        cfg!(feature = "content"),
        c.search.content_search_folders.len(),
        cfg!(windows) && c.search.windows_fast_index
    );
    let adapters = rayobar_metrics::gpu::Devices::default().sample();
    println!(
        "GPU sensors: {}",
        if adapters.is_empty() {
            "n/a".into()
        } else {
            adapters
                .iter()
                .map(|g| g.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        }
    );
    println!("Web providers: {:?}", c.web.providers);
}
