# Configuration

Run `rayobar doctor` to find the per-user file. On Linux this is normally
`~/.config/rayobar/config.toml`. Parent directories are not required for defaults.
Copy only the settings you want to change from [default.toml](../config/default.toml).
Tables merge recursively. Lists replace defaults. Check edits with `rayobar config check`.
Unknown keys and invalid choices produce a nonzero exit. Do not put secrets in TOML.
Settings for future phases are parsed but have no runtime effect yet.
