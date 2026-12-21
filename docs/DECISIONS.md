# Decisions

## P0

- RayoBar replaces the working title everywhere. Cargo packages use the rayobar- prefix, and the installed executable is rayobar. Keep future crates dependency-free until their phases.
- Pin stable 1.100.1 for repeatable builds. The workspace floor is 1.89 because the selected portal library requires it. Limit Cargo to two jobs and omit debug symbols to reduce peak memory. Use Rust's bundled LLD through the Linux x86-64 compiler driver.
- serde derives typed settings. toml parses the embedded and user tables. directories resolves per-user paths. thiserror preserves library errors. Only the binary uses anyhow to attach startup context.
- Missing config means use the embedded file. Unreadable or invalid config stops startup. Merge tables recursively and replace arrays so an empty list can disable a feature. An empty web list and no model provide a local-only first run.
- Use the host's existing Git identity for the requested local phase commits. No remote publishing.
