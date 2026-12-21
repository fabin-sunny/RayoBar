//! Parse a deliberately small grammar. Never interpret arbitrary arguments as a query.
use anyhow::{Result, bail};
use rayobar_core::events::{Intent, Mode};

pub const HELP: &str = "RayoBar
  rayobar                 Start the bar or show the running instance
  rayobar --hidden        Start minimized at login
  rayobar toggle
  rayobar show [--mode cmd|web|sys]
  rayobar quit
  rayobar doctor
  rayobar config check";

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Help,
    Check,
    Doctor,
    Start(bool),
    Send(Intent),
}

pub fn parse(args: &[&str]) -> Result<Action> {
    Ok(match args {
        [] => Action::Start(true),
        ["--hidden"] => Action::Start(false),
        ["--help" | "-h"] => Action::Help,
        ["config", "check"] => Action::Check,
        ["doctor"] => Action::Doctor,
        ["toggle"] => Action::Send(Intent::Toggle),
        ["quit"] => Action::Send(Intent::Quit),
        ["show"] => Action::Send(Intent::Show(None)),
        ["show", "--mode", mode] => Action::Send(Intent::Show(Some(match *mode {
            "cmd" => Mode::Command,
            "web" => Mode::Web,
            "sys" => Mode::Metrics,
            _ => bail!("mode must be cmd, web or sys"),
        }))),
        _ => bail!("unknown arguments, try rayobar --help"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_command_payload() {
        assert_eq!(
            parse(&["show", "--mode", "cmd"]).unwrap(),
            Action::Send(Intent::Show(Some(Mode::Command)))
        );
        assert!(parse(&["show", "--mode", "cmd", "echo"]).is_err());
        assert!(parse(&["run"]).is_err());
    }
}
