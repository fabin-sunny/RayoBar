//! Local manifests describe trusted programs. A declaration grants no authority.
//! Only an explicit tool review can produce an invocable request.
pub mod client;
pub mod manifest;
mod permissions;
pub use permissions::{Authorized, Request, Stage};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("MCP file or pipe error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid MCP JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Invalid MCP manifest. Check the name, absolute executable and tool list.")]
    Manifest,
    #[error(
        "Use /mcp extension tool {{}} with a configured tool and up to 8 KiB of JSON arguments."
    )]
    Usage,
    #[error("MCP permissions or server changed. Review again.")]
    Changed,
    #[error("Invalid, unsupported or oversized MCP reply")]
    Protocol,
}
