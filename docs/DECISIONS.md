# Decisions

## P0

- RayoBar replaces the working title everywhere. Cargo packages use the rayobar- prefix, and the installed executable is rayobar. Keep future crates dependency-free until their phases.
- Pin stable 1.100.1 for repeatable builds. The workspace floor is 1.89 because the selected portal library requires it. Limit Cargo to two jobs and omit debug symbols to reduce peak memory. Use Rust's bundled LLD through the Linux x86-64 compiler driver.
- serde derives typed settings. toml parses the embedded and user tables. directories resolves per-user paths. thiserror preserves library errors. Only the binary uses anyhow to attach startup context.
- Missing config means use the embedded file. Unreadable or invalid config stops startup. Merge tables recursively and replace arrays so an empty list can disable a feature. An empty web list and no model provide a local-only first run.
- Use the host's existing Git identity for the requested local phase commits. No remote publishing.

## P1

- iced 0.14 supplies the native event loop and widgets. tiny-skia is the provisional low-dependency build. The optional gpu feature adds wgpu. Use ICED_BACKEND=tiny-skia or ICED_BACKEND=wgpu in dual builds until renderer measurements and automatic selection in P8.
- iced_layershell 0.19.1 targets iced 0.14. Its iced_exdevtools dependency fails against the non-exhaustive keyboard enum in winit-core 0.31.0-beta.5. Lock winit-core and winit-common to the compatible beta.2 pair. Keep the feature build in CI.
- wayland-client checks the actual registry for layer-shell v4 (on-demand focus). winit 0.30.13 ignores visibility changes on Wayland, so the daemon recreates Wayland surfaces. Reuse the desktop window on Windows and X11.
- global-hotkey handles Windows and X11. ashpd requests the compositor grant on Wayland. x11rb 0.13 matches winit's dependency and handles explicit focus and RandR monitor placement for unmanaged windows. windows-sys provides the equivalent foreground and monitor calls.
- interprocess binds the named pipe or Linux abstract Unix socket before UI initialization. Linux peers must have the same effective UID. Tokio drives IPC and portal signals on a dedicated thread. A bounded channel wakes iced without polling.
- tracing routes application events through tracing-subscriber with a target filter. tracing-appender writes rotating files off the UI thread. Do not log message contents.
- Allow the zero-clause BSD license used by interprocess dependencies recvmsg and doctest-file. Keep advisory warnings visible. The optional GPU chain through cryoglyph still resolves lru 0.16.4 (RUSTSEC-2026-0253). Recheck before distributing GPU builds.
