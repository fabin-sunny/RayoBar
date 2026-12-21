//! Fail closed until the xtask implementation is available.
fn main() -> std::process::ExitCode {
    eprintln!("xtask is unsupported in this build");
    std::process::ExitCode::FAILURE
}
