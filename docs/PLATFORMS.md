# Platforms

Run `cargo run -- doctor` and `cargo run -- config check` on each desktop.
Linux-hosted Windows cross-checks cover compilation only. Native Windows focus,
DPI, compositor keyboard grants and overlay stacking require desktop tests.

## Desktop checklist

Start `rayobar --hidden` once at sign-in, then bind `rayobar toggle` using an absolute path if the desktop lacks your shell PATH.

- Windows 10/11 — check Alt+Space conflicts, foreground focus after every reopen, moving between monitors at different scales and absence from the taskbar. Verify a second launch shows the same window.
- X11 — check Ctrl+Space, keyboard input, Esc, a second toggle and placement on the pointer monitor.
- GNOME Wayland — test accepting and declining GlobalShortcuts. For fallback, set a custom shortcut in Keyboard settings to run `rayobar toggle`. Check the selected window backend with `rayobar doctor`.
- KDE Wayland — try the portal grant and a custom command in Shortcuts. Check the optional overlay with `cargo run --features wayland-layershell -- doctor` and then run without doctor.
- Sway — add `bindsym Ctrl+space exec rayobar toggle` to the compositor config if needed.
- Hyprland — use `bind = CTRL, SPACE, exec, rayobar toggle` in a hyprlang config if needed.
- On KDE, Sway and Hyprland with layer-shell support, verify overlay stacking, on-demand keyboard input and no leftover input region after Escape. Some compositors require a click for on-demand focus.
- For the optional Windows helper, check UAC occurs only after explicit opt-in and only for the helper.

## Search checks

1. Set roots to a temporary folder and launch RayoBar. Type part of a filename, rename the file from a terminal and verify the results update while the bar is open.
2. Try a localized application name, a partial path and an excluded folder. Verify the selected row, clipboard and reveal actions.
3. On Windows, try both a Start Menu shortcut and a packaged application. On Linux, try a Flatpak or Snap export if installed. Check terminal launching in a path with spaces.

### Optional Windows NTFS snapshot

1. Start RayoBar normally once. Set search.windows_fast_index to true
   and select narrow local roots. Quit the resident. Run `rayobar doctor`
   to find the cache path. The directory must belong to your account.
2. Build `cargo build --release -p rayobar-indexerd`. Check the executable
   location and trust its parent directory before elevating.
3. In an administrator **Command Prompt** for the same account, run
   `rayobar-indexerd.exe --confirm-read-ntfs C > "%LOCALAPPDATA%\RayoBar\cache\ntfs.jsonl"`.
   Substitute the drive letter and cache directory if necessary. Use
   cmd.exe for byte-preserving redirection. Protect this filename export.
4. Close the administrator prompt. Run RayoBar as a normal user. The initial
   snapshot is a hint. A regular scan still runs to establish watches and
   correct stale names. Repeat the export to update the startup hint.
   To disable it, clear the flag and remove the exported file.
5. Check cancellation at UAC, a disabled journal, missing or truncated
   output, excluded folders, a rename during export and a low-permission
   account. The resident refuses an elevated token. Never elevate the UI.

This is a manual snapshot helper, not a privileged service. It requires an
existing journal. The helper checks it twice and reads changes during MFT
enumeration. The underlying library's iterator may recreate the journal if
another administrator removes it between the last check and iterator setup.
Do not run during volume maintenance.

## Packaging and release checks

Run `cargo xtask package` from the repository root with the default target
directory. Outputs go in `dist/`. The Linux x86-64 script requires cargo-deb,
tar, squashfs-tools and the upstream appimagetool AppImage on PATH as
`appimagetool` or in APPIMAGETOOL. Set APPIMAGE_RUNTIME to an absolute path
to a type 2 x86-64 runtime. Linux packaging uses curl, binutils and xz.
The first run caches two checksum-pinned Debian 12 packages in
`target/packaging/glibc-2.36` for linking. Installed apps use the host
runtime. The packager rejects imports newer than glibc 2.36. Normal
`cargo build --release` still targets the host and uses optimization level 3.

- Open each Linux format, check `--help` and verify one resident handles a
  second launch. The Debian package installs the optional user service.
  Choose either the app login switch or `systemctl --user enable --now rayobar.service`.
  The latter expects /usr/bin/rayobar and a graphical user session.
- On Windows install NSIS 3. Quit the resident before upgrading. Test the
  optional login component, launch from Start, sign out and back in, and
  uninstall. Confirm the account's settings and data survive removal.
- The tag workflow packages both systems and publishes checksums and
  artifacts on a v-prefixed tag. Review changed upstream AppImage tool
  digests before replacing the pinned values. Binaries are unsigned.

## Centering and focus

The shortcut and `rayobar toggle` open a fresh, centered 500 × 56 field.
Try opening Metrics, pressing Escape, then using the shortcut again. The
field should be empty. Try the same sequence after opening Settings. Clicking
another window dismisses the bar when hide-on-blur is enabled.

On Windows and X11, the bar opens on the pointer monitor. A supported
layer-shell compositor centers the overlay. On GNOME Wayland, RayoBar uses
a local XWayland display when available so the popup can set its position.
The GlobalShortcuts portal still handles the shortcut. Other X11 clients
on the same display may be able to observe input. To keep native Wayland
isolation, launch with `RAYOBAR_NATIVE_WAYLAND=1 rayobar`. Native Wayland
toplevel placement, stacking and focus are controlled by the compositor.

## Glass and transparency

System, light and dark themes share a transparent surface. RayoBar requests
a native backdrop from Windows DWM, a blur region on supporting X11 desktops
and winit blur on supporting Wayland toplevels. Support varies with desktop,
graphics driver and accessibility settings. The layer-shell view uses the
painted glass without requesting compositor blur. X11 needs a compositing
manager for the desktop to show through. RayoBar never reads desktop pixels.

Check both [light](screenshots/light.png) and [dark](screenshots/compact.png)
themes over a busy window. Verify the edges stay transparent, the command
risk labels remain legible and Escape dismisses all input regions.
