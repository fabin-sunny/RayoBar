//! The UI sends only the latest query. Indexing and ranking own separate threads so
//! a cold scan never stalls the launcher or delays application matches.
pub mod frecency;
pub mod index;
pub mod rank;

use index::{Index, exclude::Rules, watcher};
use rayobar_core::{config::Search, paths::Paths};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    File,
    Folder,
    App,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub name: String,
    pub path: String,
    pub kind: Kind,
    pub score: u64,
}

#[derive(Clone, Debug)]
pub enum Update {
    Results {
        query: String,
        hits: Vec<Hit>,
        complete: bool,
    },
    WatchLimit,
    Unavailable,
}

enum Request {
    Query(String),
    Snapshot(Index, bool),
    Opened(String),
    Stop,
}
pub struct Engine {
    tx: mpsc::Sender<Request>,
    revision: Arc<AtomicU64>,
    _guard: watcher::Guard,
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.tx.send(Request::Stop);
    }
}

impl Engine {
    pub fn start(
        settings: &Search,
        paths: &Paths,
        emit: impl Fn(Update) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let revision = Arc::new(AtomicU64::new(0));
        let current = revision.clone();
        let snapshots = tx.clone();
        let guard = watcher::start(
            Rules::new(settings, paths),
            paths.cache.join("names.idx"),
            move |idx, hint| {
                let _ = snapshots.send(Request::Snapshot(idx, hint));
            },
        )?;
        let home = paths.home.clone();
        let usage = paths.data.join("usage.json");
        std::thread::Builder::new()
            .name("rayobar-query".into())
            .spawn(move || {
                let apps = rayobar_platform::apps::discover(&home);
                let mut history = frecency::History::load(&usage);
                let mut index = Index::default();
                let mut query = String::new();
                while let Ok(first) = rx.recv() {
                    for request in std::iter::once(first).chain(rx.try_iter()) {
                        match request {
                            Request::Stop => return,
                            Request::Query(q) => query = q,
                            Request::Snapshot(snapshot, hint) => {
                                if hint {
                                    emit(if snapshot.base.is_none() {
                                        Update::Unavailable
                                    } else {
                                        Update::WatchLimit
                                    });
                                }
                                index = snapshot;
                            }
                            Request::Opened(path) => {
                                let _ = history.record(path, &usage);
                            }
                        }
                    }
                    if query.is_empty() {
                        continue;
                    }
                    let version = current.load(Ordering::Relaxed);
                    let cancel = || current.load(Ordering::Relaxed) != version;
                    for quick in [true, false] {
                        let hits = rank::search(&query, &index, &apps, &history, quick, cancel);
                        if cancel() {
                            break;
                        }
                        if !quick || !hits.is_empty() {
                            emit(Update::Results {
                                query: query.clone(),
                                hits,
                                complete: !quick && index.base.is_some(),
                            });
                        }
                    }
                }
            })?;
        Ok(Self {
            tx,
            revision,
            _guard: guard,
        })
    }

    pub fn query(&self, value: String) {
        self.revision.fetch_add(1, Ordering::Relaxed);
        let _ = self.tx.send(Request::Query(value));
    }
    pub fn opened(&self, path: String) {
        let _ = self.tx.send(Request::Opened(path));
    }
}
