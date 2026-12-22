//! Use the real OS watcher without relying on a user's home tree or application catalog.
use rayobar_core::{config::Config, paths::Paths};
use rayobar_search::index::{Index, exclude::Rules, watcher};
use std::{
    fs,
    sync::mpsc,
    time::{Duration, Instant},
};

#[test]
fn changes_under_one_second() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let paths = Paths {
        home: dir.join("home"),
        cache: dir.join("cache"),
        data: dir.join("data"),
        config: dir.join("config"),
    };
    fs::create_dir_all(paths.home.join("target")).unwrap();
    fs::write(paths.home.join("target/ignored"), "").unwrap();
    fs::create_dir_all(&paths.cache).unwrap();
    let cache = paths.cache.join("names.idx");
    fs::write(&cache, b"bad data").unwrap();
    let (tx, rx) = mpsc::channel();
    let _guard = watcher::start(
        Rules::new(&Config::parse("").unwrap().search, &paths),
        cache,
        move |idx, _| {
            let _ = tx.send(idx);
        },
    )
    .unwrap();
    let initial = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(initial.base.unwrap().is_empty());
    let wait = |condition: fn(&Index) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(1);
        loop {
            let idx = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
            if condition(&idx) {
                break;
            }
        }
    };
    let a = paths.home.join("first.txt");
    let b = paths.home.join("second.txt");
    fs::write(&a, "hello").unwrap();
    wait(|idx| idx.all().any(|(p, _)| p.ends_with("first.txt")));
    fs::rename(&a, &b).unwrap();
    wait(|idx| idx.all().count() == 1 && idx.all().any(|(p, _)| p.ends_with("second.txt")));
    fs::remove_file(b).unwrap();
    wait(|idx| idx.all().next().is_none());
}

#[test]
fn a_rescan_after_trim_includes_changes_while_asleep() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths {
        home: dir.path().join("home"),
        cache: dir.path().join("cache"),
        data: dir.path().join("data"),
        config: dir.path().join("config"),
    };
    fs::create_dir(&paths.home).unwrap();
    let (tx, rx) = mpsc::channel();
    let guard = watcher::start(
        Rules::new(&Config::parse("").unwrap().search, &paths),
        paths.cache.join("names.idx"),
        move |index, _| {
            let _ = tx.send(index);
        },
    )
    .unwrap();
    let next = || rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(next().base.is_some());
    guard.trim();
    assert!(next().base.is_none());
    fs::write(paths.home.join("new.txt"), "data").unwrap();
    guard.resume();
    for _ in 0..3 {
        if next().all().any(|(p, _)| p.ends_with("new.txt")) {
            return;
        }
    }
    panic!("post-trim scan did not find new file")
}
