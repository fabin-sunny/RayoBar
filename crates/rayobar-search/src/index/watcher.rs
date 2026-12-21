//! Subscribe before scanning each directory. Non-recursive watches keep ignored
//! build trees and network mounts out of the kernel watch budget, too.
use super::{Index, exclude::Rules, store::Store, walker::walk};
use notify::{
    Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::{ModifyKind, RemoveKind},
};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc},
    time::{Duration, Instant},
};

enum Change {
    Path(PathBuf, bool),
    Rescan,
    Stop,
}
pub struct Guard(mpsc::Sender<Change>);
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = self.0.send(Change::Stop);
    }
}

struct Watches {
    backend: Option<RecommendedWatcher>,
    fallback: bool,
    seen: HashSet<PathBuf>,
}
impl Watches {
    fn add(&mut self, path: &Path) {
        if self.seen.insert(path.into())
            && let Some(w) = &mut self.backend
            && w.watch(path, RecursiveMode::NonRecursive).is_err()
        {
            self.fallback = true;
        }
    }
}

fn baseline(cache: &Path, rules: &Rules, entries: Vec<(String, bool)>) -> std::io::Result<Index> {
    Ok(Index {
        base: Some(Arc::new(Store::build(cache, rules.scope(), entries)?)),
        ..Index::default()
    })
}

pub fn start(
    rules: Rules,
    cache: PathBuf,
    publish: impl Fn(Index, bool) + Send + 'static,
) -> std::io::Result<Guard> {
    let (tx, rx) = mpsc::channel();
    let guard = Guard(tx.clone());
    std::thread::Builder::new()
        .name("rayobar-index".into())
        .spawn(move || {
            rayobar_platform::files::low_priority();
            if let Ok(base) = Store::load(&cache, rules.scope()) {
                publish(
                    Index {
                        base: Some(Arc::new(base)),
                        ..Index::default()
                    },
                    false,
                );
            }
            let backend = RecommendedWatcher::new(
                move |event: notify::Result<notify::Event>| {
                    let Ok(event) = event else {
                        let _ = tx.send(Change::Rescan);
                        return;
                    };
                    if event.need_rescan() {
                        let _ = tx.send(Change::Rescan);
                        return;
                    }
                    if matches!(
                        event.kind,
                        EventKind::Access(_)
                            | EventKind::Modify(ModifyKind::Data(_) | ModifyKind::Metadata(_))
                    ) {
                        return;
                    }
                    let tree = matches!(
                        event.kind,
                        EventKind::Remove(RemoveKind::Folder | RemoveKind::Any)
                            | EventKind::Modify(ModifyKind::Name(_))
                    );
                    for path in event.paths {
                        let _ = tx.send(Change::Path(path, tree));
                    }
                },
                Config::default().with_follow_symlinks(false),
            )
            .ok();
            let watches = Arc::new(Mutex::new(Watches {
                fallback: backend.is_none(),
                backend,
                seen: HashSet::new(),
            }));
            let scan = |path: &Path| {
                let watches = watches.clone();
                if let Ok(mut w) = watches.lock() {
                    w.add(path);
                }
                walk(path, &rules, move |p| {
                    if let Ok(mut w) = watches.lock() {
                        w.add(p);
                    }
                })
            };
            let mut last_scan = Instant::now();
            let mut index = Index::default();
            let mut rebuild = true;
            let mut hinted = false;
            loop {
                if rebuild {
                    let entries = rules.roots.iter().flat_map(|root| scan(root)).collect();
                    match baseline(&cache, &rules, entries) {
                        Ok(new) => index = new,
                        Err(_) => {
                            publish(index, true);
                            return;
                        }
                    }
                    last_scan = Instant::now();
                    rebuild = false;
                }
                let fallback = watches.lock().is_ok_and(|w| w.fallback)
                    || rules.roots.iter().any(|r| !r.is_dir());
                publish(index.clone(), fallback && !hinted);
                hinted |= fallback;
                let wait = if !index.changes.is_empty() {
                    Duration::from_secs(3)
                } else if fallback {
                    Duration::from_secs(60).saturating_sub(last_scan.elapsed())
                } else {
                    Duration::from_secs(86400)
                };
                let first = match rx.recv_timeout(wait) {
                    Ok(change) => change,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        if fallback && last_scan.elapsed() >= Duration::from_secs(60) {
                            rebuild = true;
                        } else if !index.changes.is_empty() {
                            let entries = index.all().map(|(p, d)| (p.to_owned(), d)).collect();
                            if let Ok(new) = baseline(&cache, &rules, entries) {
                                index = new;
                            }
                        }
                        continue;
                    }
                };
                std::thread::sleep(Duration::from_millis(35));
                let mut paths = std::collections::HashMap::new();
                for change in std::iter::once(first).chain(rx.try_iter().take(4096)) {
                    match change {
                        Change::Stop => return,
                        Change::Rescan => rebuild = true,
                        Change::Path(p, tree) if rules.permits(&p) => {
                            *paths.entry(p).or_insert(false) |= tree;
                        }
                        _ => {}
                    }
                }
                if paths.len() > 1024
                    || index.changes.len() > 8192
                    || (fallback && last_scan.elapsed() >= Duration::from_secs(60))
                {
                    rebuild = true;
                }
                if rebuild {
                    continue;
                }
                for (path, tree) in paths {
                    let Some(text) = path.to_str() else { continue };
                    let metadata = path.symlink_metadata().ok();
                    let kind = metadata
                        .as_ref()
                        .filter(|m| m.is_file() || m.is_dir())
                        .map(|m| m.is_dir());
                    if tree && kind.is_none() {
                        if let Ok(mut w) = watches.lock() {
                            w.seen.retain(|p| !p.starts_with(&path));
                        }
                        let children: Vec<_> = index
                            .all()
                            .filter(|(p, _)| Path::new(p).starts_with(&path))
                            .map(|(p, _)| p.to_owned())
                            .collect();
                        for child in children {
                            index.changes.insert(child, None);
                        }
                    }
                    index.changes.insert(text.into(), kind);
                    if kind == Some(true) {
                        for (name, dir) in scan(&path) {
                            index.changes.insert(name, Some(dir));
                        }
                    }
                }
            }
        })?;
    Ok(guard)
}
