# RayoBar release notes

## v0.1.0

The first version of RayoBar opens as a small, centered search field. The results panel appears as you type. Local search and monitoring work without an account or API key.

### Desktop and search

- Open a fresh search with **Ctrl+Space** on Linux or **Alt+Space** on Windows. The resident process also accepts `toggle`, `show` and `quit` commands.
- Search applications, files and folders by partial name or path. A local index watches configured folders for changes.
- Open a match, reveal it in a file manager, copy its path or start a terminal.
- Choose Horizon, Light or the system theme. The app icon uses a cyan text cursor as the stem of the R.

### System monitor

- Open `/sys` for live resource graphs, a 60-sample history and sortable processes.
- Inspect available sensors and GPU readings, configure threshold alerts and review process termination before acting.

### Web search and optional AI

- Submit a query with `?` and **Enter**. Results include numbered links, titles and snippets. Search providers support ordered failover and a five-minute default cache.
- Choose Groq with GPT-OSS 20B or OpenRouter Free for web-only summaries. Each service has a separate system keyring entry.
- Review individual network requests, enable direct submission for web-only answers or choose **Sources only**. Search links remain useful when a model is unavailable.
- Configure a separate compatible model for system explanations and command proposals. Review each command before execution. MCP extensions require separate configuration and permissions.

### Defaults and limitations

- New installations start in local-only mode. Web providers, AI, command planning, extensions, alerts and start on login are disabled.
- The standard build searches filenames and paths. Content indexing, local GGUF inference and the Wayland layer-shell backend require optional build features. The Windows NTFS snapshot helper is opt-in.
- Wayland shortcut support depends on the desktop. Some setups need a custom binding to `rayobar toggle`. Transparency and available hardware readings also depend on the host.
- Free AI services can rate-limit requests. Numbered citations point to search results and do not establish that an answer is accurate.

See the [installation instructions](README.md#install), [configuration guide](docs/CONFIG.md) and [security model](docs/SECURITY.md).
