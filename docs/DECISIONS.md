# Decisions

## P0

- RayoBar replaces the working title everywhere. Cargo packages use the rayobar- prefix, and the installed executable is rayobar. Keep future crates dependency-free until their phases.
- Pin stable 1.100.1 for repeatable builds. The workspace floor is 1.89 because the selected portal library requires it. Limit Cargo to two jobs and omit debug symbols to reduce peak memory. Use Rust's bundled LLD through the Linux x86-64 compiler driver.
- serde derives typed settings. toml parses the embedded and user tables. directories resolves per-user paths. thiserror preserves library errors. Only the binary uses anyhow to attach startup context.
- Missing config means use the embedded file. Unreadable or invalid config stops startup. Merge tables recursively and replace arrays so an empty list can disable a feature. An empty web list and no model provide a local-only first run.
- Use the host's existing Git identity for the requested local phase commits. No remote publishing.

## P1

- iced 0.14 supplies the native event loop and widgets. tiny-skia is the provisional low-dependency build. The optional gpu feature adds wgpu. Use ICED_BACKEND=tiny-skia or ICED_BACKEND=wgpu in dual builds until renderer measurements and automatic selection in P8.
- iced_layershell 0.19.1 targets iced 0.14. Its iced_exdevtools dependency fails against the non-exhaustive keyboard enum in winit-core 0.31.0-beta.5. Lock winit-core and winit-common to the compatible beta.2 pair. Keep the feature build in CI.
- wayland-client checks the actual registry for layer-shell v4 (on-demand focus). winit 0.30.13 ignores visibility changes on Wayland, so the daemon recreates Wayland surfaces. Reuse the desktop window on Windows and X11.
- global-hotkey handles Windows and X11. ashpd requests the compositor grant on Wayland. x11rb 0.13 matches winit's dependency and handles explicit focus and RandR monitor placement for unmanaged windows. windows-sys provides the equivalent foreground and monitor calls.
- interprocess binds the named pipe or Linux abstract Unix socket before UI initialization. Linux peers must have the same effective UID. Tokio drives IPC and portal signals on a dedicated thread. A bounded channel wakes iced without polling.
- tracing routes application events through tracing-subscriber with a target filter. tracing-appender writes rotating files off the UI thread. Do not log message contents.
- Allow the zero-clause BSD license used by interprocess dependencies recvmsg and doctest-file. Keep advisory warnings visible. The optional GPU chain through cryoglyph still resolves lru 0.16.4 (RUSTSEC-2026-0253). Recheck before distributing GPU builds.

## P2

- Keep the custom sorted filename array after the measured prefix comparison in PERFORMANCE.md. fst and criterion are bench-only. nucleo supplies literal fuzzy scoring. Prefix results appear before the exhaustive path pass, and a revision counter interrupts obsolete queries.
- memmap2 provides read-only mappings. Use a direct file mapping only when the OS verifies immutability. For ordinary editable cache files, read into a private anonymous mapping and seal it read-only. This costs a copy but keeps a concurrent truncate from faulting the process.
- tempfile atomically replaces snapshots and usage data. crc32fast detects accidental corruption, not malicious edits. RYB1 stores UTF-8 paths, a scope identifier and a checksum. Rebuild from the filesystem on unknown formats or changed scope. Skip non-UTF-8 paths rather than opening a lossy substitute.
- ignore runs two walkers. notify subscribes per directory to skip excluded trees. Compact changes after three quiet seconds. libc sets Linux nice and idle I/O priority. Use idle thread priority on Windows because an idle process class would also deprioritize the UI.
- freedesktop-desktop-entry decodes localized manifests without gettext. The windows crate enumerates current-user WinRT packages. opener handles default open and reveal. Fixed desktop actions live in rayobar-exec and pass separate arguments. serde_json stores bounded-age local usage history.

## P3

- sysinfo 0.40.5 raises the workspace floor to Rust 1.95. Its selective refresh API keeps process command lines and environments out of snapshots. Run it without multithread after the memory comparison in PERFORMANCE.md.
- Use sysinfo's PDH GPU Engine counters on Windows and query GPU Adapter Memory separately for system-wide dedicated usage. Multiple adapters show one aggregate memory row. Linux reads DRM sysfs and hwmon. Optional nvml-wrapper supports NVIDIA via dynamic loading.
- Use native power supply and SystemPowerStatus APIs for charge. Avoid a second system-information library. Per-process network rates are unavailable through sysinfo. Display n/a without attributing interface totals to individual programs.
- The visible overview retains 60 sample slots. Switching panels resets deltas and avoids graphing time spent away. Process CPU uses sysinfo's per-core convention, so a multi-threaded process can exceed 100%.

## P4

- Keep approval as a move-only Rust capability, separate from serializable plans. Only the review button issues it. SHA-256 covers the whole review and timestamp. Instant provides monotonic expiry. A channel revision prevents stale view events from approving new text.
- Use a conservative shell-specific tokenizer with no expansion or evaluation. proptest mutates surrounding tokens. Restrict dry runs to independently read-only commands. Synthesize a quoted listing only for a simple rm operand. Prefer OS trash in prompts. Avoid an unmaintained trash library and arbitrary command rewrites.
- command-group provides process groups and Windows jobs. Tokio drains both pipes concurrently. Cap at 1 MiB per command and retain the last 32 KiB of display text. regex supplies best-effort audit filtering.
- schemars generates strict output schemas. jsonschema validates required nullable fields before typed decoding. Disable external schema resolution. Use serde_json for model and audit data.
- reqwest uses rustls and explicit ring to avoid a heavier native build on this host. This provider lacks hybrid post-quantum support and rustls marks its constructor deprecated. Revisit AWS-LC for distribution. url parses loopback hosts, with redirects and proxies disabled.

## P5

- Reuse the shared HTTP gate and reqwest. Even localhost metasearch can forward queries upstream. Local-only mode therefore blocks all web search. Seven-second provider timeouts start after consent.
- scraper parses DuckDuckGo result anchors and text without executing markup. Ignore redirects and custom URL schemes. Skip optional article downloads to reduce remote exposure and latency.
- Cache up to 48 query results in memory. Synthesis always uses the current numbered snippets. Bounds checking cannot validate the truth of an answer. Return sources after invalid citations or synthesis failure.

## P6

- Keep one System for live panels and one-shot diagnostics. Read requests take two samples on the metrics thread to establish a fresh rate. The thread returns to sleeping after a request when no panel is active.
- netstat2 enumerates TCP listeners through native APIs. Skip PID attachment on Linux, discard the Windows table PID and expose only deduplicated port numbers. UDP has no listen state and is excluded.
- Explanation turns alternate between a typed observation request and an answer. A final answer can include an optional proposal only when commands are enabled. Process table termination uses a locally constructed numeric PID proposal, with the same kill switch, quotas and RUN confirmation.
## P7

- Use keyring 4.2's portable entry API. The OS backend uses Secret Service on Linux and Credential Manager on Windows. Resolve secrets off the UI thread for the chosen service. Keys entered in the form stay out of TOML and Debug output.
- First run checks a loopback /models endpoint. The same form serves onboarding and preferences. Saving atomically replaces the typed configuration. This normalizes formatting and removes file comments. Desktop shortcuts are probed before saving where the platform allows. Wayland resolves conflicts in the desktop portal.
- Privacy changes take effect in the serial job worker on save. Both cloud-enabled modes require an explicit Send once click for every request, including retries. Cloud allowed authorizes configuring cloud services while preserving preview consent. Offline disables HTTP even on loopback.
- Use notify-rust for desktop alerts, winreg for the per-user Windows Run entry and an XDG autostart file on Linux. Background checks run at ten-second intervals only with alerts enabled. A 15-minute cooldown applies to each category. Keep temperatures from unknown or GPU-only sensors out of CPU alerts.
- Local inference is an opt-in llama-cpp-2 build. Accept a trusted local GGUF, cap the context at 4,096 tokens and output at 1,024, use two CPU threads, serialize model lifetimes and release memory between requests. The generic instruction prompt may require a compatible instruct model. JSON validation stays mandatory.

## P8

- Make Tantivy optional and RAM-only. Use a single writer thread, a narrow extension allowlist and byte caps. Search on an explicit content: prefix so filename typing never triggers reading documents.
- Use usn-journal-rs behind the Windows helper feature. Require the setting and a second explicit CLI switch. Use a manually launched helper with stdout redirection to avoid a persistent elevated process and arbitrary output paths in privileged code. The normal resident validates scope, path ancestry and a completion marker before accepting a snapshot. Continue nonprivileged reconciliation.
- Trim by sending separate messages to the query and index workers. Drop mappings but keep the kernel watches registered. A generation number invalidates pending timeouts after a show. A resumed scan reconciles changes accumulated during sleep.
- The upstream global-hotkey 0.11.0 X11 event loop always sleeps 50 ms. After measuring p95 above our target, keep its Linux sources under rayobar-platform/vendor with original licenses and use rustix poll on the X11 connection in place of that sleep. The same timeout handles non-X11 channel work. Windows still uses the registry release. Retest when updating the library.

## P9

- Use the existing Tokio, Serde and JSON dependencies for a narrow stdio MCP client. A local tool list keeps discovery from starting an untrusted program. SHA-256 and tempfile reuse the existing verification and atomic save approach.
- Keep extension trust, individual tool trust and invocation separate. Start a fresh process per call. Disable invocation when offline because third-party programs have independent network access.
- Use a per-user NSIS installer, cargo-deb, a tar archive and a type 2 AppImage. Only a tag runs publication. Pin packaging downloads by digest and review updates to continuous builds explicitly.

## Visual design

- The folded R remains the desktop and installer icon. A small line drawing identifies search in the launcher. Removing the image widget also removes the image decoding dependency from the default build.
- Draw the translucent tint, highlight and rim in a canvas behind the controls. The fixed highlight needs no animation loop. Request native blur opportunistically, with no screen capture. Keep body opacity high enough for command review on bright desktops.

## Packaging verification

- Use the GUI subsystem on Windows. Attach to an existing terminal for CLI output to avoid allocating a console at desktop login.
- The level 3 Linux binary imported GLIBC_2.43 from the build machine and reached 20,173,616 bytes. Keep level 3 in Cargo.toml. For Linux distribution, link against the Debian 12 libc and libm interfaces and optimize the final crate and LTO for size. Check the versioned symbols before assembling packages.

## Compact launcher

- Open a 500 × 56 logical pixel input on each shortcut. Reserve the wider 680 pixel layout for controls such as metrics tabs and command review. Both runners read size from the same state. Leave first-run choices in Settings so the first shortcut works immediately.
- Resolve system light and dark preferences into neutral palettes. Preserve explicit color and text for command risk.
- Center the actual window on the active monitor. A layer surface with no anchors is centered by the compositor. On GNOME use a local XWayland popup when available and keep the portal shortcut. A native toplevel cannot require exact coordinates. Document the isolation tradeoff and opt-out.
- Coalesce focus loss for 90 ms. A focus event or a later show invalidates a pending blur event. Escape cancels immediately.

## Web overviews

- The OpenRouter Free preset uses the existing chat-completions client and requires web-only mode. Merely disabling command plans still leaves the system explanation loop available.
- Scope summary credentials by both purpose and endpoint. Keep generic environment credentials out of this mode.
- Keep search and inference separate. Search providers only receive their own credentials. The model receives the question and numbered titles and snippets. The UI keeps the search provider's original URLs.
- Ask OpenRouter to match the response schema and exclude providers that collect data. Keep the source list when no compatible free endpoint is available.
- Keep the web approval preview readable by decoding the immutable request, with a separate full request view. Dropping its approval channel skips inference and retains the retrieved sources.
- Restrict OpenRouter fallbacks to free models. Every route carries the same structured-output and privacy requirements. Only a new reviewed request retries a failed network call.
