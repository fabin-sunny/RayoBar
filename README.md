<p align="center">
  <img src="assets/icons/RayoBar.png" width="88" alt="RayoBar cursor monogram">
</p>
<h1 align="center">RayoBar</h1>
<p align="center">
  A keyboard launcher for Linux and Windows, built with Rust.<br>
  Find a file, open an app or check what's using your CPU without leaving your desktop.
</p>
<p align="center">
  <a href="#first-version">v0.1.0</a> ·
  <a href="#install">Install</a> ·
  <a href="#shortcuts">Shortcuts</a> ·
  <a href="#web-search-and-ai">Web search and AI</a> ·
  <a href="#build-from-source">Build from source</a>
</p>

![The compact Horizon search bar centered on a monochrome desktop](docs/screenshots/compact.png)

Press **Ctrl+Space** on Linux or **Alt+Space** on Windows. RayoBar opens as a single translucent field. Start typing to see matches, press **Enter** to open one and **Esc** to get back to work. Each shortcut launch starts with an empty field.

**Local search and system monitoring work offline.** Web search and AI are optional and off by default.

## First version

**v0.1.0** brings together a launcher, a system monitor and an optional web search view. The default Horizon theme pairs a charcoal surface with a cyan cursor. Choose [Light](docs/screenshots/light.png) or follow the system theme in Settings.

| Find apps and files | Inspect system activity |
| --- | --- |
| ![A search for RayoBar matches folders, images and Markdown files](docs/screenshots/launcher.png) | ![System overview with resource graphs and a process list](docs/screenshots/system.png) |
| Match partial names and paths. Reveal a file, copy its path or open a terminal in its folder. | Follow CPU, memory, disk and network activity. Sort processes and inspect available GPU and sensor readings. |

| Search the web | Read an AI overview |
| --- | --- |
| ![Web results for a question about the phases of the Moon](docs/screenshots/web-results.png) | ![Sample AI explanation of why the sky is blue with numbered sources](docs/screenshots/overview-example.png) |
| Browse links and snippets without sending results to an AI service. | Read a short answer above the links. The screenshot uses sample text. |

See the [v0.1.0 release notes](CHANGELOG.md) for first-version features, defaults and limitations.

## Install

Choose the package for your desktop from the repository's **Releases** section when available. To run directly from a checkout, [build from source](#build-from-source).

| Platform | Package | How to launch |
| --- | --- | --- |
| Fedora and other x86-64 Linux desktops | `RayoBar-x86_64.AppImage` | Make it executable, then run it from a permanent location. |
| Debian or Ubuntu on amd64 | `rayobar_amd64.deb` | Run `sudo apt install ./rayobar_amd64.deb`, then launch RayoBar. |
| Linux x86-64, standalone | `RayoBar-linux-x86_64.tar.gz` | Extract and run `RayoBar/usr/bin/rayobar`. |
| Windows 10 or 11 | `RayoBar-Setup.exe` | Run the per-user installer and open RayoBar from Start. |

### Fedora quick start

From the directory containing the downloaded AppImage, install it for your account and launch it.

```sh
install -Dm755 RayoBar-x86_64.AppImage "$HOME/.local/bin/rayobar"
"$HOME/.local/bin/rayobar"
```

On GNOME Wayland, if the shortcut is unavailable, open **Settings → Keyboard → Custom Shortcuts**. Bind **Ctrl+Space** to the absolute path printed by this command, including the word `toggle`.

```sh
printf '%s\n' "$HOME/.local/bin/rayobar toggle"
```

The toggle command needs a running instance. Enable **Start hidden at login** in RayoBar or launch it once each session. See the [desktop guide](docs/PLATFORMS.md) for KDE, Sway, Hyprland and Windows.

## Shortcuts

| Key or input | Action |
| --- | --- |
| **Ctrl+Space** on Linux · **Alt+Space** on Windows | Show or hide the bar |
| **↑** / **↓** · **Enter** | Select a match and open it |
| **Ctrl+Enter** | Reveal the selected item |
| **Ctrl+Shift+C** | Copy its path |
| **Shift+Enter** | Open a terminal |
| **Ctrl+M** or `/sys` | Open the system monitor |
| `? why does the moon have phases` | Submit a web question with **Enter** |
| **Tab** / **Shift+Tab** | Cycle through modes |
| **Ctrl+1** through **Ctrl+4** | Jump to search, commands, web or metrics |
| **Ctrl+,** or `/settings` | Open settings |
| **Esc** | Cancel the active request and dismiss the bar |

## Web search and AI

For links alone, open **Ctrl+, → Web & privacy**, enable a search provider such as DuckDuckGo and choose **Ask each time**. Start a query with `?` and press **Enter**. If an AI provider is configured, **Sources only** skips the summary.

To add an overview above the links, follow these steps.

1. Open **AI provider** and choose **Groq** or **OpenRouter Free**.
2. Paste a matching [Groq key](https://console.groq.com/keys) or [OpenRouter key](https://openrouter.ai/settings/keys) and click **Save changes**. Each preset stores its key separately in the system keyring.
3. Under **Web & privacy**, check that a search provider is enabled. Choose **Send on Enter** for direct answers or **Ask each time** to review requests.
4. Type `? why is the sky blue` and press **Enter**. Open **Full details** to check the source URLs and snippets.

<details>
<summary>View Groq settings and request details</summary>

![Groq selected in AI provider settings with the web-only restriction shown](docs/screenshots/groq.png)

With **Ask each time**, the search and the summary are separate requests. Choose **Full request** to inspect the body. **Send once** allows one request.

The search service receives your query. The web-only model receives your question and numbered result titles and snippets. Neither preset gives the model tools to read files, inspect settings or run commands. Anything you type into the question can be sent, so leave out secrets. Provider retention policies and free quotas vary.

See [provider configuration](docs/CONFIG.md#web-answers) for model names, data controls and fallback behavior.

</details>

## Local data and advanced features

By default RayoBar indexes names under your home directory, skips hidden items and watches for changes. Set `search.roots = []` in the configuration for apps only. Restart after changing folders. Run `rayobar doctor` to locate the configuration and `rayobar config check` to validate it.

<details>
<summary>Command review, system explanations and extensions</summary>

These features require separate configuration. The Groq and OpenRouter Free presets are restricted to web overviews.

- With a compatible model and command proposals enabled, type `> show disk usage`. Review each command before clicking **Run**. Destructive steps also require typing **RUN**. Privileged proposals cannot run inside the bar.
- With a model allowed to use system readings, try `/explain why is my fan loud?`.
- With an MCP extension configured, use `/mcp sample echo {}` to review a tool call. Replace the example names with your server and tool.

Risk classification can miss dangerous commands. Native extensions run with your account permissions. Read the [security guide](docs/SECURITY.md) before enabling them.

</details>

## Build from source

Install Rust through rustup. The [toolchain file](rust-toolchain.toml) pins the compiler. Linux builds need a C toolchain and LLD. Windows builds use the Visual Studio C++ build tools and Windows SDK.

```sh
cargo build --release --locked
cargo run --release --locked -- doctor
cargo run --release --locked
```

The standard build uses CPU rendering. Optional features include `gpu`, `nvidia`, `content`, `wayland-layershell` on Linux and `local-inproc` for local GGUF inference. Model weights are separate.

<details>
<summary>Developer checks, benchmarks and packaging</summary>

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo xtask measure-rss
cargo xtask bench
cargo xtask package
```

See the [packaging guide](docs/PLATFORMS.md) for additional tools. Packages are written to `dist/`.

</details>

## Documentation

[Configuration](docs/CONFIG.md) · [Security](docs/SECURITY.md) · [Desktop integration](docs/PLATFORMS.md) · [Performance](docs/PERFORMANCE.md) · [Architecture](docs/ARCHITECTURE.md) · [Design decisions](docs/DECISIONS.md) · [Rust development notes](docs/LEARNING.md)

## License

Choose either the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE).
