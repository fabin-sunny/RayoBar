//! Fixed development workflows only. Never interpret a string as shell syntax.
use std::{
    env,
    process::{Command, ExitCode},
};
fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let mut cmd = match args.next().as_deref() {
        Some("measure-rss") => {
            #[cfg(windows)]
            let mut c = {
                let mut c = Command::new("powershell.exe");
                c.args(["-NoProfile", "-File", "scripts/measure_idle_rss.ps1"]);
                c
            };
            #[cfg(not(windows))]
            let mut c = {
                let mut c = Command::new("bash");
                c.arg("scripts/measure_idle_rss.sh");
                c
            };
            if let Some(id) = args.next() {
                let Ok(pid) = id.parse::<u32>() else {
                    return ExitCode::FAILURE;
                };
                c.arg(pid.to_string());
            }
            c
        }
        Some("package") => {
            #[cfg(windows)]
            let mut c = Command::new("powershell.exe");
            #[cfg(windows)]
            c.args(["-NoProfile", "-File", "packaging/windows/package.ps1"]);
            #[cfg(not(windows))]
            let mut c = Command::new("bash");
            #[cfg(not(windows))]
            c.arg("packaging/linux/package.sh");
            c
        }
        Some("bench") => {
            let mut c = Command::new("cargo");
            c.args(["bench", "--locked", "-p", "rayobar-bench"]);
            c
        }
        _ => {
            eprintln!("cargo xtask measure-rss [PID] | bench | package");
            return ExitCode::FAILURE;
        }
    };
    if args.next().is_none() && cmd.status().is_ok_and(|s| s.success()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
