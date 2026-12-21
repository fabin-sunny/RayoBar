# Architecture

The app owns process startup and diagnostics. Core owns shared types, offline
configuration and paths. Platform adapters belong in rayobar-platform. Only
rayobar-exec will own command execution. UI code must never call its runner.
The remaining crates reserve boundaries for later phases.

The resident holds the IPC listener for its lifetime. OS hotkeys and IPC both
feed a bounded Intent channel. An iced daemon consumes the stream even without
windows. The view emits messages and the update function emits effects that
the winit or layer-shell runner translates into native operations.
