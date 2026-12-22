//! Hints are explanatory only. Undoing a command requires a separate reviewed proposal.
use crate::plan::Review;

pub fn hint(r: &Review) -> Option<&'static str> {
    let c = r.command().ok()?;
    if r.preview {
        return None;
    }
    if c.starts_with("gio trash ") || c.starts_with("trash ") {
        Some("Restore the item from the desktop Trash.")
    } else if r.step().ok()?.reversible && r.risk().ok()? >= crate::risk::Risk::Modifies {
        Some("Check the affected paths. Review a separate undo command before restoring changes.")
    } else {
        None
    }
}
