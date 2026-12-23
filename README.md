<img src="assets/icons/RayoBar.png" alt="RayoBar monogram with a cyan cursor" width="92">

# RayoBar

RayoBar is a keyboard launcher for Windows 10/11 and Linux. Search files and
applications, see system activity or review a proposed command without leaving
your current desktop. Local search and metrics work without a model or API key.

![A compact Horizon glass search field centered over the desktop](docs/screenshots/compact.png)

## Get started

Install the per-user Windows setup, use the Linux Debian package, or mark
the AppImage executable and launch it. The tarball also contains the standalone
binary under `RayoBar/usr/bin`. Press **Ctrl+Space** on Linux or **Alt+Space**
on Windows. Each shortcut press that opens RayoBar starts a fresh search.
On Wayland you can bind `rayobar toggle` in your compositor.

Press **Ctrl+,** to choose your shortcut, folders and appearance. The default
**Horizon** theme uses a translucent charcoal surface and a thin teal edge.
Choose **System** to follow your desktop or [Light](docs/screenshots/light.png)
for a pale surface.

![Local matches expand below the search field](docs/screenshots/launcher.png)

| Input | Action |
| --- | --- |
| Type a name or partial path | Search applications, files and folders |
| ↑ / ↓ and Enter | Select and open |
| Ctrl+Enter, Ctrl+Shift+C, Shift+Enter | Reveal, copy path, open terminal |
| Ctrl+M or `/sys` | Inspect metrics and processes |
| `> show disk usage` | Ask for a command plan |
| `?search terms` | Search configured web providers |
| `/explain why is my fan loud?` | Ask a configured model about system readings |
| `/mcp sample echo {}` | Review a configured extension tool |
| Ctrl+, or `/settings` | Edit preferences |
| Tab / Shift+Tab, Ctrl+1 through Ctrl+4 | Cycle modes or select search, commands, web or metrics |
| Esc | Dismiss and cancel the active request |

![RayoBar system overview with live measurements](docs/screenshots/system.png)

## Web overviews

Press **Ctrl+,** and open **AI provider**. Choose **Groq** with a
[Groq key](https://console.groq.com/keys) or **OpenRouter Free** with an
[OpenRouter key](https://openrouter.ai/settings/keys). Paste the matching key
and click **Save changes**. Type `? why do rainbows form` and press Enter.
Under **Web & privacy**, choose **Send on Enter** for a direct overview
above numbered links. This applies to explicit web submissions only.
With **Ask each time**, review the search request and then the summary request.
Choose **Full request** to inspect the exact body. Each **Send once** permits
one request. **Sources only** skips AI and shows the web results. Escape cancels.
Use **Full details** to see the URLs and full snippets.

[Web search results](docs/screenshots/web-results.png) ·
[Example overview with sample text](docs/screenshots/overview-example.png)
 · [Web and privacy settings](docs/screenshots/web-privacy.png)

Both presets summarize web results only. They block AI system explanations
and command planning. The search provider receives your query, and your selected AI
service receives the question and numbered result titles and
snippets. Keep private information out of web queries.
See [web setup and limits](docs/CONFIG.md#web-answers).

## Privacy and commands

RayoBar starts with local-only privacy, no web providers, no extensions and
command planning disabled. Configure a local OpenAI-compatible server or
choose a remote provider in Settings. Cloud requests require review unless you enable
**Send on Enter** for web-only AI. Secrets belong in the system key store or environment.

A plan requires a **Run** click for each step. Destructive steps also require
typing **RUN**. Privileged proposals cannot run inside the bar. The classifier
is heuristic. Read the exact command before approving it. An extension is a
separate native program with your account permissions. Read the
[security guide](docs/SECURITY.md) before granting trust.

## Build and diagnose

Use rustup and the pinned toolchain. Linux builds need a C toolchain and
LLD. Windows builds use the Visual Studio C++ build tools and Windows SDK.

```sh
cargo build --release --locked
cargo run -- doctor
cargo run -- config check
cargo run -- --hidden
# In another terminal
cargo run -- toggle
cargo run -- show --mode sys
cargo run -- quit
```

The standard build uses the CPU renderer. Optional Cargo features include
`gpu`, `nvidia`, `content`, `wayland-layershell` on Linux and `local-inproc`
for a local GGUF model. No model weights are included.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --offline
cargo xtask measure-rss
cargo xtask bench
cargo xtask package
```

Read the [configuration examples](docs/CONFIG.md), [desktop and packaging
guide](docs/PLATFORMS.md), [measurements](docs/PERFORMANCE.md),
[architecture](docs/ARCHITECTURE.md), [decisions](docs/DECISIONS.md)
and [phase-by-phase Rust notes](docs/LEARNING.md).

Licensed under MIT or Apache-2.0 at your choice.
