# Studying RayoBar

## P0

1. Cargo's workspace shares dependency versions and one lockfile across crates.
2. The default member makes `cargo run` pick the app even with several binaries.
3. `include_str!` embeds the documented defaults without runtime file access.
4. The merge consumes the override table so Rust can move keys and arrays directly.
5. Serde enums express finite choices and reject typos before startup.
6. The question mark operator propagates errors. The binary adds the path for context.
7. Unit tests parse strings to avoid modifying a developer's real configuration.

## P1

1. A socket bind is an atomic election. Two simultaneous launches cannot both own the endpoint.
2. Reserving capacity before acknowledging a request bounds work and avoids accepting a request after receiver shutdown.
3. The Tokio runtime moves into an I/O thread. Its tasks wake only when work arrives.
4. An iced task unfolds the receiver into a stream of typed messages.
5. Pure update logic decides which effect to request. Each runner translates effects to platform actions.
6. The native registration guard stays in main until the event loop exits. Dropping it would unregister the shortcut.
7. Cargo features remove optional dependencies at compile time. The registry probe makes the final choice at runtime.

## P2

1. Store borrows path slices from a mapping. Rust keeps the mapping alive while any row borrows it.
2. A sorted array gives binary prefix lookup with a single offset per record.
3. Arc shares each immutable baseline. A small map overlays edits and deletion markers.
4. A watch guard sends a stop message on drop. Directory events are coalesced before querying metadata.
5. A revision counter lets new input interrupt old fuzzy scans without blocking the event loop.
6. Criterion compares candidate retrieval separately from ranking, which also scores path matches.
7. A real temporary directory tests OS delivery and corruption recovery without touching personal files.

## P3

1. One worker owns System and its process cache. Nothing in the view locks live OS state.
2. A blocking receive sleeps indefinitely when hidden. A timed receive drives visible sampling.
3. The Source trait allows a fake to test elapsed time without reading real process data.
4. Option separates missing readings from true zeroes. The first rate sample needs a baseline.
5. Arc shares a snapshot with iced. The history stores five scalar values per tick.
6. Canvas draws each sparkline from a bounded deque, leaving gaps for missing samples.
7. Windows PDH handles are released by a Drop guard even when a counter read fails.

## P4 — Approvals

1. Pattern matching separates shell tokens from separators without evaluating text.
2. Ord combines local and reported risk by taking their maximum.
3. A consumed, non-Clone approval cannot be reused through safe Rust.
4. A schema checks JSON shape while domain validation checks meaning.
5. Dropping a oneshot sender wakes a waiting cancellation future.
6. select! races pipe drainage against cancellation and timeout.
7. A Drop guard cleans up the process group if the future is abandoned.
8. Hash links help identify edits when you have a trusted final digest.

## P5 — Web answers

1. A provider trait lets tests replace HTTP with a local fake.
2. A VecDeque bounds cache growth and Instant avoids wall-clock jumps.
3. Early returns distinguish empty results from provider failure.
4. Borrowed strings allow validating citation ranges without copying prose.
5. A parsed URL lets the launcher enforce a scheme allowlist before opening.
6. Numbering is stable because the view retains the same Arc as the answer.

## P6 — Read-only system tools

1. One channel carries display changes and on-demand reads.
2. A oneshot sender routes a snapshot back to exactly one requester.
3. The Tools trait can return observations but has no method for mutation.
4. Enum variants close off unrecognized model actions at decode time.
5. A bounded observation vector counts tool calls independently of retries.
6. A scripted provider tests the loop without a model, network or real process.

## P7 — Preferences and secrets

1. A separate draft type keeps secrets outside the serializable schema.
2. A custom Debug implementation hides the input key even in UI events.
3. A temporary file is synced before atomic replacement.
4. spawn_blocking keeps synchronous keystore calls off both event loops.
5. Typed TOML validation runs on startup and again before a save.
6. Instant models alert durations and cooldowns without trusting wall time.
7. A feature gate keeps native inference dependencies out of normal builds.

## P8 — Measurement and optional work

1. A feature flag keeps large dependencies out of ordinary binaries.
2. An immutable baseline and cheap Arc clones make cache release predictable.
3. The idle generation prevents a stale timer from closing a newly shown bar.
4. A bounded reader enforces content limits even if a file grows during a read.
5. A RAM index avoids persisting extracted text.
6. A Windows-only binary isolates the privilege boundary from the GUI.
7. End-to-end timing includes scheduling, IPC or input and display work that microbenchmarks omit.

## P9 · Extensions and delivery

1. Generic AsyncRead and AsyncWrite let pipes and in-memory tests share a protocol.
2. A bounded reader limits allocation before Serde parses a message.
3. A BTreeMap of tool sets separates server trust from each tool grant.
4. A private field prevents callers from constructing an Authorized request directly.
5. Moving that value into the process runner prevents accidental reuse.
6. The xtask binary selects platform packaging commands at compile time.

## Visual design

1. A stack draws the glass canvas behind the normal interactive widgets.
2. A rounded path clips the tint, reflection and rim to one silhouette.
3. Gradient stops use logical coordinates so the glass scales with its window.
4. A canvas path draws the magnifying glass at the current display scale.
5. Both runners use the same theme helpers for the result list and live panels.

## Compact launcher

1. Bar::size derives both dimensions from query and panel state.
2. Returning the same small size while hidden keeps the next show predictable.
3. An iced subscription passes desktop appearance changes through the normal update loop.
4. A delayed message carries a generation number so refocusing cancels stale dismissals.
5. Resizing and activation are separate so rearranging results never steals focus.

## Horizon and web overviews

1. The dark palette supplies shared colors for the glass surface, selection, charts and risk indicators.
2. A settings draft holds a masked key outside the serializable configuration.
3. The worker checks the request mode before reading credentials or consulting a local tool.
4. The web crate builds a short list of numbered titles and snippets. Source URLs stay in the results view.
5. A test drops the approval sender after inspecting the outbound JSON. This exercises the request boundary without a network connection.

## Web result states

1. An enum separates a validated AI answer, a failed request and a deliberate choice to view sources only.
2. A pending consent channel belongs to one preview. Dropping the last sender lets the waiting worker return without sending anything.
3. An indexed button opens a search result. Model text has no action handler.
4. Tabs share one draft, so moving between sections keeps edits and saving applies the whole form.
5. The UI displays a shorter summary of each result. The original titles, URLs and snippets remain available under Full details.
