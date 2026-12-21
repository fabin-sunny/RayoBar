# Security

No command execution is enabled. A configuration file, provider response or IPC
message must never grant approval. The planned risk classifier is heuristic
defense in depth and provides no sandbox. Command approval must bind the exact
shell, command, time and working directory. No telemetry.
