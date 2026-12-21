//! Keep startup validation ahead of the event loop, so even a broken config can be diagnosed.
mod doctor;
use anyhow::{Context, Result, bail};
use rayobar_core::{config::Config, paths::Paths};

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let paths = Paths::discover()?;
    let config = Config::load(&paths.config);
    if args == ["doctor"] {
        doctor::print(&paths, config.as_ref().ok());
    }
    let _config = config.with_context(|| paths.config.display().to_string())?;
    match args.as_slice() {
        ["doctor"] => (),
        ["config", "check"] => println!("Valid configuration ({})", paths.config.display()),
        [] | ["--help" | "-h"] => println!("RayoBar\n  rayobar doctor\n  rayobar config check"),
        _ => bail!("unknown arguments, try rayobar --help"),
    }
    Ok(())
}
