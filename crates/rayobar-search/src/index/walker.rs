//! Run two low-priority walkers. Accumulate per worker to avoid a lock per path.
use super::exclude::Rules;
use ignore::{WalkBuilder, WalkState};
use std::{path::Path, sync::Mutex};

pub fn walk(
    root: &Path,
    rules: &Rules,
    watch: impl Fn(&Path) + Send + Sync + 'static,
) -> Vec<(String, bool)> {
    if !root.is_dir() {
        return Vec::new();
    }
    let rules = rules.clone();
    let mut builder = WalkBuilder::new(root);
    builder
        .threads(2)
        .standard_filters(false)
        .follow_links(false)
        .filter_entry(move |entry| {
            let keep = entry.depth() == 0 || !rules.skip(entry.path());
            if keep && entry.file_type().is_some_and(|k| k.is_dir()) {
                watch(entry.path());
            }
            keep
        });
    let batches = Mutex::new(Vec::new());
    struct Batch<'a>(&'a Mutex<Vec<(String, bool)>>, Vec<(String, bool)>);
    impl Batch<'_> {
        fn push(&mut self, item: (String, bool)) {
            self.1.push(item);
        }
    }
    impl Drop for Batch<'_> {
        fn drop(&mut self) {
            if let Ok(mut all) = self.0.lock() {
                all.append(&mut self.1);
            }
        }
    }
    builder.build_parallel().run(|| {
        let mut batch = Batch(&batches, Vec::new());
        let mut started = false;
        Box::new(move |entry| {
            if !started {
                rayobar_platform::files::low_priority();
                started = true;
            }
            if let Ok(item) = entry
                && item.depth() != 0
                && let Some(kind) = item.file_type()
                && (kind.is_dir() || kind.is_file())
                && let Some(path) = item.path().to_str()
            {
                batch.push((path.to_owned(), kind.is_dir()));
            }
            WalkState::Continue
        })
    });
    batches.into_inner().unwrap_or_default()
}
