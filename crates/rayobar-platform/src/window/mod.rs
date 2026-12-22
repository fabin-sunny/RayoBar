//! Pick the surface before starting the event loop. A Wayland toplevel cannot be hidden by winit.
mod detect;
pub use detect::*;
#[cfg(all(target_os = "linux", feature = "wayland-layershell"))]
mod layershell_mode;
pub mod winit_mode;

/// Called once by main before starting any worker, portal, logger or graphics
/// runtime. iced's dual renderer chooses its compositor from ICED_BACKEND.
pub fn choose_renderer(choice: rayobar_core::config::Renderer) {
    use rayobar_core::config::Renderer;
    let backend = match choice {
        Renderer::Gpu => "wgpu",
        Renderer::Cpu => "tiny-skia",
        Renderer::Auto => {
            if std::env::var_os("ICED_BACKEND").is_some() {
                return;
            }
            "tiny-skia"
        }
    };
    #[cfg(target_os = "linux")]
    if !std::fs::read_dir("/proc/self/task").is_ok_and(|tasks| tasks.count() == 1) {
        return;
    }
    // SAFETY: Startup is single-threaded here, before any concurrent environment
    // readers exist. Windows additionally synchronizes environment mutation.
    unsafe { std::env::set_var("ICED_BACKEND", backend) }
}
