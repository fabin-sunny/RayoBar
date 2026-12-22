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
