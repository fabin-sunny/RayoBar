//! Per-user startup only. Store a fixed executable path and a fixed switch.
//! Never use search input or a shell expression in an autostart entry.
use std::io;
pub fn configure(enabled: bool) -> io::Result<()> {
    let path = std::env::current_exe()?;
    // AppImage mounts are ephemeral. Only use its outer location when this
    // process is actually running from the advertised mount.
    #[cfg(target_os = "linux")]
    let path = match (std::env::var_os("APPDIR"), std::env::var_os("APPIMAGE")) {
        (Some(dir), Some(image))
            if enabled && path == std::path::PathBuf::from(&dir).join("usr/bin/rayobar") =>
        {
            let image = std::path::PathBuf::from(image);
            if !image.is_absolute() || !image.is_file() {
                return Err(io::ErrorKind::InvalidInput.into());
            }
            image
        }
        _ => path,
    };
    let exe = path.to_str().ok_or(io::ErrorKind::InvalidInput)?;
    if exe.contains(['\n', '\r', '"']) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    #[cfg(windows)]
    {
        use winreg::{RegKey, enums::HKEY_CURRENT_USER};
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")?;
        if enabled {
            return key.set_value("RayoBar", &format!("\"{exe}\" --hidden"));
        }
        missing_ok(key.delete_value("RayoBar"))
    }
    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        let dir = directories::BaseDirs::new()
            .ok_or(io::ErrorKind::NotFound)?
            .config_dir()
            .join("autostart");
        let file = dir.join("rayobar.desktop");
        if !enabled {
            return missing_ok(std::fs::remove_file(file));
        }
        if exe.contains(['$', '`', '\\']) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        std::fs::create_dir_all(&dir)?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        writeln!(
            temp,
            "[Desktop Entry]\nType=Application\nName=RayoBar\nExec=\"{}\" --hidden\nTerminal=false",
            exe.replace('%', "%%")
        )?;
        temp.persist(file)?;
        Ok(())
    }
}
fn missing_ok(r: io::Result<()>) -> io::Result<()> {
    match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}
