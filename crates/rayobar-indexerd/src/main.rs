//! Fail closed until the indexerd implementation is available.
fn main() -> std::process::ExitCode {
    eprintln!("rayobar-indexerd is unsupported in this build");
    std::process::ExitCode::FAILURE
}
