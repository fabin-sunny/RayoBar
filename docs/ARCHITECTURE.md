# Architecture

The app owns process startup and diagnostics. Core owns shared types, offline
configuration and paths. Platform adapters belong in rayobar-platform. Only
rayobar-exec owns command execution. UI code must never call its runner.

The resident holds the IPC listener for its lifetime. OS hotkeys and IPC both
feed a bounded Intent channel. An iced daemon consumes the stream even without
windows. The view emits messages and the update function emits effects that
the winit or layer-shell runner translates into native operations.

Search has a scan worker and a query worker. The scan worker publishes a
read-only snapshot plus pending changes. The query worker searches applications
and filename prefixes first, then searches every path. A new keystroke
invalidates the previous scan. Results carry their original query so the
view can reject stale messages. An action always targets a selected row.

The metrics worker creates Live on the first visible panel. It retains the
system object while hidden, sleeping on its receiver. Only the visible panel
is refreshed. An overview includes the top CPU processes, aggregate metrics
and a rolling minute of readings. No process mutation API is exposed here.

Command requests use a separate Tokio worker. Job holds the cancellation
receiver. A planning job returns data in a tagged event. Run jobs additionally
carry a move-only Approval. Only the UI review branch can create these jobs.
The worker serializes operations and waits for group cleanup before shutdown.
Cloud previews use a different channel from execution approval. They expire
when the request is dropped. No shell invocation crosses the IPC socket.

The MCP client accepts generic async streams. The UI can request an inspection
and advance the displayed permission stage. The worker serializes grant writes
and verifies the manifest again before producing a single-use Authorized value.
Only rayobar-exec spawns the program. Tool responses end at a text view.
