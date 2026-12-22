//! The mapped baseline stays immutable. Changed paths shadow it until the next compaction.
pub mod exclude;
pub mod store;
pub(crate) mod walker;
pub mod watcher;

use std::{collections::HashMap, sync::Arc};
use store::Store;

#[derive(Clone, Default)]
pub struct Index {
    pub base: Option<Arc<Store>>,
    pub changes: HashMap<String, Option<bool>>,
}

impl Index {
    pub fn all(&self) -> impl Iterator<Item = (&str, bool)> {
        self.base
            .iter()
            .flat_map(|s| s.iter())
            .filter(|(p, _)| !self.changes.contains_key(*p))
            .chain(
                self.changes
                    .iter()
                    .filter_map(|(p, kind)| kind.map(|d| (p.as_str(), d))),
            )
    }
}
