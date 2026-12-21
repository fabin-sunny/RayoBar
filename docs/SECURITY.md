# Security

No command execution is enabled. A configuration file, provider response or IPC
message must never grant approval. The planned risk classifier is heuristic
defense in depth and provides no sandbox. Command approval must bind the exact
shell, command, time and working directory. No telemetry.

IPC accepts a single navigation opcode per connection. Linux verifies kernel
peer UIDs. Windows uses the named pipe's default security descriptor. The
endpoint hash namespaces user directories and is not a secret. Never extend
this protocol with commands, arbitrary text or approvals.

Search caches include filenames and usage timestamps. They remain local.
The index stores no file contents. Selecting an application or opening a file
invokes the desktop handler, which may execute code. Treat unfamiliar shortcuts
and executable files as untrusted. Cache checksums detect damage only.
