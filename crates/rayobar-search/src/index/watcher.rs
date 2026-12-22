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
    Trim,
    Resume,
    Path(PathBuf, bool),
    Rescan,
    Stop,
}
pub struct Guard(mpsc::Sender<Change>);
impl Guard {
    pub fn trim(&self) {
        let _ = self.0.send(Change::Trim);
    }
    pub fn resume(&self) {
        let _ = self.0.send(Change::Resume);
    }
}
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
            #[cfg(windows)]
            if rules.fast
                && let Ok(index) = import(&cache, &rules)
            {
                publish(index, false);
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
            let mut suspended = false;
            loop {
                if suspended {
                    index = Index::default();
                    publish(index.clone(), false);
                    loop {
                        match rx.recv() {
                            Ok(Change::Resume) => {
                                suspended = false;
                                rebuild = true;
                                break;
                            }
                            Err(_) | Ok(Change::Stop) => return,
                            _ => (),
                        }
                    }
                    if let Ok(base) = Store::load(&cache, rules.scope()) {
                        publish(
                            Index {
                                base: Some(Arc::new(base)),
                                ..Index::default()
                            },
                            false,
                        );
                    }
                }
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
                        Change::Trim => suspended = true,
                        Change::Resume => {
                            if suspended {
                                rebuild = true;
                            }
                            suspended = false
                        }
                        Change::Rescan => rebuild = true,
                        Change::Path(p, tree) if rules.permits(&p) => {
                            *paths.entry(p).or_insert(false) |= tree;
                        }
                        _ => {}
                    }
                }
                if suspended {
                    continue;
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

/// Treat the optional snapshot as untrusted, scoped data. A normal rescan
/// still sets watches, reconciles stale names and covers other drives.
#[cfg(any(windows, test))]
fn import(cache: &Path, rules: &Rules) -> std::io::Result<Index> {
    use std::io::{BufRead, BufReader, ErrorKind, Read};
    let file = std::fs::File::open(cache.with_file_name("ntfs.jsonl"))?;
    let mut lines = BufReader::new(file.take(512 * 1024 * 1024)).lines();
    let invalid = || std::io::Error::from(ErrorKind::InvalidData);
    if lines.next().transpose()?.as_deref() != Some(&format!("RAYOBAR-NTFS-1 {}", rules.scope())) {
        return Err(invalid());
    }
    let mut entries = vec![];
    for line in lines {
        let line = line?;
        if line == "END" {
            return baseline(cache, rules, entries);
        }
        let (p, dir): (String, bool) = serde_json::from_str(&line).map_err(|_| invalid())?;
        let path = Path::new(&p);
        if !path.is_absolute()
            || path
                .components()
                .any(|c| c == std::path::Component::ParentDir)
            || !rules.permits(path)
        {
            return Err(invalid());
        }
        entries.push((p, dir));
    }
    Err(invalid())
}
#[test]
fn truncated_helper_data_is_rejected() {
    let temp = tempfile::tempdir().unwrap();
    let paths = rayobar_core::paths::Paths::discover().unwrap();
    let rules = Rules::new(
        &rayobar_core::config::Config::parse("").unwrap().search,
        &paths,
    );
    let file = temp.path().join("ntfs.jsonl");
    let header = format!("RAYOBAR-NTFS-1 {}\n", rules.scope());
    std::fs::write(&file, &header).unwrap();
    let cache = temp.path().join("names.idx");
    assert!(import(&cache, &rules).is_err());
    std::fs::write(file, header + "END\n").unwrap();
    assert!(import(&cache, &rules).is_ok());
}
