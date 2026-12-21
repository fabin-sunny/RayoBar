//! Binding atomically elects the resident. Never unlink a live socket or reuse a PID file.
use interprocess::local_socket::{
    GenericNamespaced, ListenerOptions,
    tokio::{Listener, prelude::*},
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::Path,
};

pub fn endpoint(data: &Path) -> String {
    let mut hash = DefaultHasher::new();
    data.hash(&mut hash);
    format!("rayobar-{:016x}", hash.finish())
}

pub fn bind(name: &str) -> io::Result<Listener> {
    ListenerOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .create_tokio()
}
