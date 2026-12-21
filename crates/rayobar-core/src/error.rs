//! Preserve the cause across crate boundaries without printing raw TOML or credentials.
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot locate per-user directories")]
    NoHome,
    #[error("cannot read {0}: {1}")]
    Read(PathBuf, #[source] std::io::Error),
    #[error("invalid TOML near byte {0}")]
    Syntax(usize),
    #[error("invalid configuration: {0}")]
    Invalid(String),
}
