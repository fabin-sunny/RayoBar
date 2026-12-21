# RayoBar

A keyboard-first command bar for Windows and Linux, written in Rust. Under development.

Install rustup and the platform C build tools. Run these from the repository root.

```sh
cargo run -- doctor
cargo run -- config check
cargo test --workspace
```

The binary is named `rayobar`. No setup or API key is needed. See the
[configuration guide](docs/CONFIG.md), [architecture](docs/ARCHITECTURE.md),
[design decisions](docs/DECISIONS.md) and [study notes](docs/LEARNING.md).
Licensed under MIT or Apache-2.0 at your choice.

## Run the resident

```sh
cargo run
# From a second terminal
cargo run -- toggle
cargo run -- show --mode sys
cargo run -- quit
```

Use Ctrl+Space on Linux or Alt+Space on Windows. Escape hides the bar.
Tab and Shift+Tab cycle modes. Ctrl+1 through Ctrl+4 and Ctrl+M select modes.
The first window milestone provides navigation and input. See
[desktop setup](docs/PLATFORMS.md) for portal permissions and fallbacks.

Type part of an app, folder, filename or path. Use ↑/↓ to select a match,
Enter to open, Ctrl+Enter to reveal, Ctrl+Shift+C to copy the path, and
Shift+Enter to open a terminal in the folder. Files under your home directory
are indexed by default. Change `search.roots` before first launch to limit this.

Open `/sys` or press Ctrl+M for live metrics. Use ↑/↓ to switch panels.
Click a process column header to sort. A rate needs two readings. Missing
sensors and per-process network usage display as `n/a`. Build with
`--features nvidia` to try NVML where the driver is installed.
