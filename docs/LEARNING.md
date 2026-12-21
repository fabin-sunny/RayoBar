# Studying RayoBar

## P0

1. Cargo's workspace shares dependency versions and one lockfile across crates.
2. The default member makes `cargo run` pick the app even with several binaries.
3. `include_str!` embeds the documented defaults without runtime file access.
4. The merge consumes the override table so Rust can move keys and arrays directly.
5. Serde enums express finite choices and reject typos before startup.
6. The question mark operator propagates errors. The binary adds the path for context.
7. Unit tests parse strings to avoid modifying a developer's real configuration.
