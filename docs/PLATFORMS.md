# Platforms

Run `cargo run -- doctor` and `cargo run -- config check` on each desktop.
Linux-hosted Windows cross-checks cover compilation only. Native Windows focus,
DPI, compositor keyboard grants and overlay stacking require desktop tests.

## Desktop checklist

Start `rayobar --hidden` once at sign-in, then bind `rayobar toggle` using an absolute path if the desktop lacks your shell PATH.

- Windows 10/11 — check Alt+Space conflicts, foreground focus after every reopen, moving between monitors at different scales and absence from the taskbar. Verify a second launch shows the same window.
- X11 — check Ctrl+Space, keyboard input, Esc, a second toggle and placement on the pointer monitor.
- GNOME Wayland — test accepting and declining GlobalShortcuts. For fallback, set a custom shortcut in Keyboard settings to run `rayobar toggle`. Placement, stacking and activation of a regular toplevel remain compositor-controlled.
- KDE Wayland — try the portal grant and a custom command in Shortcuts. Check the optional overlay with `cargo run --features wayland-layershell -- doctor` and then run without doctor.
- Sway — add `bindsym Ctrl+space exec rayobar toggle` to the compositor config if needed.
- Hyprland — use `bind = CTRL, SPACE, exec, rayobar toggle` in a hyprlang config if needed.
- On KDE, Sway and Hyprland with layer-shell support, verify overlay stacking, on-demand keyboard input and no leftover input region after Escape. Some compositors require a click for on-demand focus.
- For the future Windows helper, check UAC occurs only after explicit opt-in and only for the helper.

## Search checks

1. Set roots to a temporary folder and launch RayoBar. Type part of a filename, rename the file from a terminal and verify the results update while the bar is open.
2. Try a localized application name, a partial path and an excluded folder. Verify the selected row, clipboard and reveal actions.
3. On Windows, try both a Start Menu shortcut and a packaged application. On Linux, try a Flatpak or Snap export if installed. Check terminal launching in a path with spaces.
