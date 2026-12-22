//! Walks and notifications must agree. A rename into an excluded subtree must not
//! reintroduce files which the original traversal deliberately skipped.
use rayobar_core::{config::Search, paths::Paths};
use rayobar_platform::files;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

#[derive(Clone, Hash)]
pub struct Rules {
    pub fast: bool,
    pub roots: Vec<PathBuf>,
    excludes: Vec<PathBuf>,
    hidden: bool,
}

impl Rules {
    pub fn new(config: &Search, paths: &Paths) -> Self {
        let expand = |p: &PathBuf| {
            p.strip_prefix("~")
                .map_or_else(|_| p.clone(), |rest| paths.home.join(rest))
        };
        let mut excludes: Vec<_> = config.excludes.iter().map(expand).collect();
        excludes.extend(files::remote_mounts());
        excludes.extend([paths.data.clone(), paths.cache.clone()]);
        let roots = config
            .roots
            .iter()
            .map(expand)
            .filter(|p| {
                !p.to_string_lossy().starts_with(r"\\")
                    && !excludes.iter().any(|e| e.is_absolute() && p.starts_with(e))
            })
            .collect();
        Self {
            fast: cfg!(windows) && config.windows_fast_index,
            roots,
            excludes,
            hidden: config.include_hidden,
        }
    }
    pub fn scope(&self) -> u64 {
        let mut h = DefaultHasher::new();
        self.hash(&mut h);
        h.finish()
    }
    pub fn skip(&self, path: &Path) -> bool {
        (!self.hidden && files::hidden(path))
            || self.excludes.iter().any(|e| {
                if e.is_absolute() {
                    path.starts_with(e)
                } else {
                    path.ends_with(e)
                }
            })
    }
    pub fn permits(&self, path: &Path) -> bool {
        self.roots.iter().any(|root| {
            path.starts_with(root)
                && path
                    .ancestors()
                    .take_while(|p| *p != root)
                    .all(|p| !self.skip(p))
        })
    }
}
