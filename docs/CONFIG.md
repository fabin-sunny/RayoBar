# Configuration

Run `rayobar doctor` to find the per-user file. On Linux this is normally
`~/.config/rayobar/config.toml`. Parent directories are not required for defaults.
Copy only the settings you want to change from [default.toml](../config/default.toml).
Tables merge recursively. Lists replace defaults. Check edits with `rayobar config check`.
Unknown keys and invalid choices produce a nonzero exit. Do not put secrets in TOML.

## Appearance

The existing `dark` theme is now **Horizon**, the default for new installations.
A saved `general.theme = "system"` still follows the desktop. Choose **Horizon**
in Preferences for a consistent dark glass bar, or **Light** for light glass.

## Local search

`search.roots` accepts absolute paths and paths starting with a standalone
tilde component. Set it to an empty array for apps only. Directory symlinks
are not traversed. The index and usage history live in the per-user cache
and data directories. Restart after changing roots or installing new apps.

## Review commands

Set ai.provider to "openai_compatible", ai.model to an installed model and
ai.commands_enabled to true. The default endpoint is Ollama on loopback.
Restart and type `> show the working directory`, then press Enter. Review
the exact command. Enter never means Run. Each step needs its own click.
Escape cancels. Optional policy.toml beside config.toml follows
[the example](../config/policy.default.toml). A missing custom policy or
invalid policy stops startup. Even allow entries require explicit approval.

## Web answers

### Groq

Create a [Groq key](https://console.groq.com/keys). For zero retention, enable
[Zero Data Retention](https://console.groq.com/docs/your-data) in Groq Data Controls.
Press **Ctrl+,** and select **AI provider → Groq**, paste the key and save.
Under **Web & privacy**, select **Send on Enter** for direct answers. Switching
between web presets keeps this choice. Try `? why do rainbows form` and press Enter.

RayoBar sends the question and numbered web titles and snippets to
`openai/gpt-oss-20b` at `https://api.groq.com/openai/v1`. Each preset has a separate
system keyring entry. If Groq is unavailable, you still get search links.
RayoBar never retries through OpenRouter.

![Groq settings](screenshots/groq.png)

### OpenRouter Free

1. Create a dedicated [OpenRouter key](https://openrouter.ai/settings/keys).
2. Press **Ctrl+,** and choose **AI provider → OpenRouter Free**. Paste the key in the
   masked field and click **Save changes**. This picks DuckDuckGo when
   the search provider list is empty. It keeps any existing list and
   respects Offline mode. Under **Web & privacy**, turn Offline mode off,
   select **Send on Enter** for direct results or **Ask each time** for previews.
   Check the search provider order.
3. Enter `? why do rainbows form` and press Enter. With previews, the first **Send once**
   authorizes a search unless results are cached. A second preview shows
   the model request. Review the question, titles and snippets before sending.
   **Full request** displays the exact destination and request body.
   The key is used for authentication and stays out of the preview.
   **Sources only** discards the pending AI request.
4. Check the numbered sources under the overview. If synthesis fails,
   the retrieved links remain available. An invalid response may trigger
   one more request, with another preview in **Ask each time** mode. Press Escape to cancel. **Full details**
   expands the snippets and URLs. If the free provider is busy, wait a few
   minutes before choosing **Retry**. A cached search can reuse the results
   while requesting a fresh overview.

![OpenRouter Free selected in RayoBar Preferences](screenshots/openrouter.png)

The preset uses [free model fallbacks](https://openrouter.ai/docs/guides/routing/model-fallbacks)
at `https://openrouter.ai/api/v1`. A single approved request can be routed to
`liquid/lfm-3-1.7b:free`, `particle-ai/particle-1:free` or `openrouter/free`.
All routes use the same privacy rules. The preset requests
structured output and [provider filtering](https://openrouter.ai/docs/guides/routing/provider-selection)
with `require_parameters = true` and `data_collection = "deny"`. Availability
varies. Review [OpenRouter's privacy terms](https://openrouter.ai/docs/guides/privacy/data-collection)
before sending sensitive information. A free model may be rate limited.

The preset enforces `ai.web_only = true`. For another compatible server,
choose **Web overviews only** before entering its key. This blocks
`/explain`, command proposals and process termination. Leave
`ai.commands_enabled = false`. Web-only keys are stored separately in the
OS keyring under service `RayoBar` and account `web-only:<base URL>` without
a trailing slash. This mode ignores `RAYOBAR_API_KEY`.

### Other search providers

Set ai.privacy_mode to "ask_each_time" and web.providers to an ordered list,
for example `["searxng", "brave", "tavily", "duckduckgo"]`. SearXNG needs
JSON enabled in its settings.yml and web.searxng_url pointing at the instance.
Brave and Tavily use RAYOBAR_BRAVE_KEY and RAYOBAR_TAVILY_KEY. DuckDuckGo HTML
is best effort. Enter `? rust ownership` and press Enter. Each attempt shows
the destination and redacted query. A configured model receives the question,
numbered titles and snippets. Clicking a source opens it in the default
browser outside RayoBar.

## Explain a symptom

With a model configured and web-only mode off, type
`/explain why is the fan loud?` and press Enter.
Allow up to six local observations. With cloud inference, each new payload
needs review. AI commands can stay disabled for diagnosis. The Processes
panel also offers **End…** to prepare a separate termination review. Enable
commands to use it. Cancel the review to leave the process alone.

## Preferences and credentials

Press Ctrl+, or type `/settings`. Use semicolons to separate roots.
Save applies AI, web, privacy and theme changes immediately. Restart for
shortcut, indexed roots and alert changes. The form rewrites TOML formatting,
including comments. Windows uses a per-user Run entry and Linux uses
`autostart/rayobar.desktop`. Use the checkbox to remove the login entry.

The first-run Ollama probe checks only the default loopback endpoint.
Choose OpenAI compatible and enter a model. With web-only mode off, the key
field stores a replacement in the OS account named after the base URL under
service RayoBar. A blank field keeps the key. RAYOBAR_API_KEY is a fallback
for the configured server in this mode.
Store web keys under accounts brave and tavily or use their environment
variables. Use the system key manager to remove saved credentials.

Local only blocks metasearch and remote inference. Ask each time requires **Send once**.
With web-only mode enabled, `cloud_allowed` is labeled **Send on Enter**.
Pressing Enter in web mode authorizes search, selected fallback providers
and AI synthesis for that submission, including a validation retry. Typing
alone sends nothing. Other modes still require cloud request review.
Offline blocks all HTTP providers. The browser, launched applications and
approved commands have their own network access. A local server may proxy
requests. Use only trusted servers. Redaction is best effort.

The optional `--features local-inproc` build needs CMake, libclang and a C++
compiler. Select Local GGUF and enter the absolute path to a trusted instruct
model. No model is bundled. Cancelling discards the response, but a native
generation already in progress can continue until the output cap.

## Memory and optional search modes

`general.idle_trim_minutes` defaults to 0. A positive number drops the
hidden window, mapped names and in-memory content index after that many
minutes. The watcher remains registered. Showing again reads the cache and
reconciles it with a filesystem scan.

Build with `cargo build --release --features content`, then list absolute
folders or home-relative folders in `search.content_search_folders`.
Enter `content:phrase` to run a Tantivy query. This is explicit and local.
The RAM index includes UTF-8 md, txt, rs, toml, csv, json, log and rst files
up to 512 KiB each with a total input budget of 64 MiB. It refreshes on
demand after 60 seconds. It skips symlink entries. A large tree can take
time to enumerate. Use small, trusted folders without credentials.

A build with `--features gpu` includes both graphics backends.
`general.renderer` accepts auto, cpu or gpu. Auto uses tiny-skia unless
ICED_BACKEND is set. A CPU-only build reports a clear error for gpu.

## Local MCP extensions

Build a harmless test server with `cargo build -p rayobar-mcp --example echo`.
In your config add the following table, then create `echo.toml` alongside it.

```toml
[extensions]
list = ["echo.toml"]
```

```toml
name = "sample"
executable = "/absolute/path/to/RayoBar/target/debug/examples/echo"
args = []
tools = ["echo"]
```

Use an absolute .exe path on Windows, with TOML single quotes around a
backslash path. Only use trusted, self-contained programs. Run
`rayobar config check`, restart, and enter `/mcp sample echo {"note":"hello"}`.
Review the executable and arguments. Click **Trust extension**, **Allow tool**
and **Invoke once**. Each future call still requires **Invoke once**. A new
tool requires a separate grant. Removing `mcp-grants.json` from the data
directory revokes all grants. Quit the bar before editing permissions.

Manifests are limited to 64 KiB. Names use ASCII letters, numbers, dots,
underscores or hyphens. Arguments must form a JSON object of up to 8 KiB.
The server must support the 2025-11-25 MCP tools protocol over stdio.
Offline mode disables invocation. No tool is exposed to the model.
