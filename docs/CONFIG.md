# Configuration

Run `rayobar doctor` to find the per-user file. On Linux this is normally
`~/.config/rayobar/config.toml`. Parent directories are not required for defaults.
Copy only the settings you want to change from [default.toml](../config/default.toml).
Tables merge recursively. Lists replace defaults. Check edits with `rayobar config check`.
Unknown keys and invalid choices produce a nonzero exit. Do not put secrets in TOML.
Settings for future phases are parsed but have no runtime effect yet.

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

Set ai.privacy_mode to "ask_each_time" and web.providers to an ordered list,
for example `["searxng", "brave", "tavily", "duckduckgo"]`. SearXNG needs
JSON enabled in its settings.yml and web.searxng_url pointing at the instance.
Brave and Tavily use RAYOBAR_BRAVE_KEY and RAYOBAR_TAVILY_KEY. DuckDuckGo HTML
is best effort. Enter `? rust ownership` and press Enter. Each attempt shows
the destination and redacted query. A configured model receives snippets
only. Clicking a source opens it in the default browser outside RayoBar.

## Explain a symptom

With a model configured, type `/explain why is the fan loud?` and press Enter.
Allow up to six local observations. With cloud inference, each new payload
needs review. AI commands can stay disabled for diagnosis. The Processes
panel also offers **End…** to prepare a separate termination review. Enable
commands to use it. Cancel the review to leave the process alone.
