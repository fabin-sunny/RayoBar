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
