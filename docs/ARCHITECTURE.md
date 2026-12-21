# Architecture

The app owns process startup and diagnostics. Core owns shared types, offline
configuration and paths. Platform adapters belong in rayobar-platform. Only
rayobar-exec will own command execution. UI code must never call its runner.
The remaining crates reserve boundaries for later phases.
