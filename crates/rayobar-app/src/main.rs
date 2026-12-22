//! IPC clients use the resident's settings. A broken config edit must never prevent quitting.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod cli;
mod doctor;
mod jobs;
#[cfg(all(target_os = "linux", feature = "wayland-layershell"))]
mod runner_layershell;
mod runner_winit;
mod runtime;
mod settings;

use anyhow::{Context, Result, bail};
use cli::Action;
use rayobar_core::{
    config::{Config, Renderer},
    events::Intent,
    paths::Paths,
};
use rayobar_platform::{hotkey::HotKey, ipc, single_instance, window::Session};

fn main() -> Result<()> {
    #[cfg(windows)]
    rayobar_platform::attach_parent_console();
    let args: Vec<_> = std::env::args().skip(1).collect();
    let action = cli::parse(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
    if action == Action::Help {
        println!("{}", cli::HELP);
        return Ok(());
    }
    let session = Session::detect();
    let overlay = matches!(action, Action::Start(_)) && session.overlay();
    let native_wayland =
        matches!(action, Action::Start(_)) && !overlay && session.prepare_toplevel();
    let paths = Paths::discover()?;
    let name = single_instance::endpoint(&paths.data);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    if let Action::Send(intent) = action {
        return rt
            .block_on(ipc::send(&name, intent))
            .context("cannot reach RayoBar, start rayobar first");
    }
    let config = Config::load(&paths.config).with_context(|| paths.config.display().to_string())?;
    #[cfg(feature = "gpu")]
    rayobar_platform::window::choose_renderer(config.general.renderer);
    let key: HotKey = config
        .general
        .hotkey
        .parse()
        .context("invalid general.hotkey")?;
    let show = match action {
        Action::Check => {
            rayobar_mcp::manifest::validate(&jobs::extension_paths(&config, &paths))?;
            settings::validate(&config).map_err(anyhow::Error::msg)?;
            rayobar_exec::policy::Policy::load(
                &paths.config.with_file_name(&config.exec.policy_file),
            )?;
            println!("Valid configuration ({})", paths.config.display());
            return Ok(());
        }
        Action::Doctor => {
            println!(
                "Local LLM reachable: {}",
                rt.block_on(rayobar_ai::provider::openai_compat::probe(&config.ai))
            );
            doctor::print(&paths, &config, session);
            return Ok(());
        }
        Action::Start(show) => show,
        _ => bail!("invalid startup action"),
    };
    #[cfg(windows)]
    if rayobar_platform::elevated() {
        bail!("Run RayoBar as a normal user. Only rayobar-indexerd supports elevation.")
    }
    let listener = match rt.block_on(async { single_instance::bind(&name) }) {
        Ok(listener) => listener,
        Err(error) => {
            if rt.block_on(ipc::send(&name, Intent::Show(None))).is_ok() {
                return Ok(());
            }
            return Err(error).context("cannot claim RayoBar IPC endpoint");
        }
    };
    if session == Session::Headless {
        bail!("no graphical session, check DISPLAY or WAYLAND_DISPLAY");
    }
    if config.general.renderer == Renderer::Gpu && !cfg!(feature = "gpu") {
        bail!("GPU renderer requires --features gpu");
    }
    settings::validate(&config).map_err(anyhow::Error::msg)?;
    if config.general.start_on_login {
        rayobar_platform::autostart::configure(true)?;
    }
    let _logs =
        rayobar_core::logging::init(&paths.data.join("logs")).map_err(anyhow::Error::from_boxed)?;
    let (tx, rx) = tokio::sync::mpsc::channel(32);
    if show {
        tx.try_send(Intent::Show(None))?;
    }
    let _registration = match session {
        Session::Windows | Session::X11 => rayobar_platform::hotkey::register(key, tx.clone())
            .map_err(|_| runtime::shortcut_unavailable())
            .ok(),
        Session::Wayland => {
            #[cfg(target_os = "linux")]
            {
                let events = tx.clone();
                rt.spawn(async move {
                    let _ = rayobar_platform::hotkey::portal_backend::listen(key, events).await;
                    runtime::shortcut_unavailable();
                });
            }
            None
        }
        Session::Headless => None,
    };
    let boot = runtime::Boot::new(config, rx, &paths, rt.handle())?;
    std::thread::Builder::new()
        .name("rayobar-io".into())
        .spawn(move || {
            if rt.block_on(ipc::serve(listener, tx)).is_err() {
                tracing::error!("IPC listener stopped");
            }
        })?;
    #[cfg(all(target_os = "linux", feature = "wayland-layershell"))]
    if overlay {
        return runner_layershell::run(boot);
    }
    runner_winit::run(boot, native_wayland)
}
