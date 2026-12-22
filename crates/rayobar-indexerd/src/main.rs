//! An explicitly launched helper exports filenames to stdout only. Never accept
//! an elevated output path, arbitrary commands or file contents from the bar.
#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("NTFS indexing is available only on Windows");
    std::process::ExitCode::FAILURE
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use rayobar_core::{config::Config, paths::Paths};
    use rayobar_search::index::exclude::Rules;
    use std::io::Write;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2
        || args[0] != "--confirm-read-ntfs"
        || args[1].len() != 1
        || !args[1].as_bytes()[0].is_ascii_alphabetic()
    {
        return Err("Expected --confirm-read-ntfs C (one local drive letter)".into());
    }
    let paths = Paths::discover()?;
    let config = Config::load(&paths.config)?;
    if !config.search.windows_fast_index || !rayobar_platform::elevated() {
        return Err("Enable windows_fast_index and run only this helper as administrator".into());
    }
    rayobar_platform::files::low_priority();
    let rules = Rules::new(&config.search, &paths);
    let files = rayobar_platform::ntfs::snapshot(char::from(args[1].as_bytes()[0]), |path| {
        rules.permits(path)
    })?;
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    writeln!(stdout, "RAYOBAR-NTFS-1 {}", rules.scope())?;
    for (path, kind) in files {
        if let Some(text) = path.to_str() {
            serde_json::to_writer(&mut stdout, &(text, kind))?;
            writeln!(stdout)?;
        }
    }
    writeln!(stdout, "END")?;
    stdout.flush()?;
    Ok(())
}
