//! Pass paths as individual arguments. The desktop handles application manifests.
//! No shell expression is constructed from search text or file metadata.
use std::{
    io,
    path::Path,
    process::{Command, Stdio},
};

pub fn open(path: &Path, app: bool) -> io::Result<()> {
    #[cfg(windows)]
    if app && path.to_string_lossy().starts_with(r"shell:AppsFolder\") {
        return opener::open(path).map_err(io::Error::other);
    }
    if !path.is_absolute() || !path.exists() {
        return Err(io::ErrorKind::NotFound.into());
    }
    #[cfg(target_os = "linux")]
    if app {
        let result = Command::new("/usr/bin/gio")
            .arg("launch")
            .arg(path)
            .stdin(Stdio::null())
            .status()?;
        return if result.success() {
            Ok(())
        } else {
            Err(io::Error::other("desktop refused launch"))
        };
    }
    opener::open(path).map_err(io::Error::other)
}
pub fn reveal(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    opener::reveal(path).map_err(io::Error::other)
}
pub fn terminal(path: &Path) -> io::Result<()> {
    if !path.is_absolute() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let cwd = if path.is_dir() {
        path
    } else {
        path.parent().ok_or(io::ErrorKind::InvalidInput)?
    };
    #[cfg(windows)]
    let candidates = ["wt.exe", "cmd.exe"];
    #[cfg(target_os = "linux")]
    let candidates = [
        "xdg-terminal-exec",
        "x-terminal-emulator",
        "gnome-terminal",
        "ptyxis",
        "konsole",
        "xterm",
    ];
    for bin in candidates {
        let mut cmd = Command::new(bin);
        #[cfg(windows)]
        if bin == "wt.exe" {
            cmd.arg("-d").arg(cwd);
        }
        if let Ok(mut child) = cmd.current_dir(cwd).stdin(Stdio::null()).spawn() {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return Ok(());
        }
    }
    Err(io::Error::other("no terminal found"))
}

/// Sources are user-selected HTTP(S) links. Never hand a file or custom protocol to the OS.
pub fn browser(link: &str) -> io::Result<()> {
    let url = url::Url::parse(link).map_err(io::Error::other)?;
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    opener::open_browser(url.as_str()).map_err(io::Error::other)
}
