# Security

AI commands are disabled by default. Treat the classifier as heuristic defense in depth. **There is no sandbox.** A read-only label can be wrong. Inspect the exact program, arguments, paths and working directory. Approved shells inherit the current user permissions and can read files, access the network, or start detached children. Offline mode applies to RayoBar providers. No telemetry.

IPC accepts a single navigation opcode per connection. Linux verifies kernel
peer UIDs. Windows uses the named pipe's default security descriptor. The
endpoint hash namespaces user directories and is not a secret. Never extend
this protocol with commands, arbitrary text or approvals.

Search caches include filenames and usage timestamps. They remain local.
The index stores no file contents. Selecting an application or opening a file
invokes the desktop handler, which may execute code. Treat unfamiliar shortcuts
and executable files as untrusted. Cache checksums detect damage only.

## Command boundary

Plans are data. Neither configuration nor IPC accepts an approval. Each Run
click issues a move-only capability for one step. The runner checks the digest,
60-second lifetime, home directory, enable flag and policy before spawning.
Each preview has its own review. Destructive steps require typing RUN and
clicking Run. Privileged commands cannot run in the bar. After confirmation
they can be copied or a blank terminal can be opened. RayoBar never asks for a
password. The display describes reported writes, which may be incomplete.

The runner starts with a narrow environment allowlist and no stdin. Cancel,
Escape or a timeout terminates the process group. Detached processes may
escape cleanup. Output caps limit display, not child resource use. The local
audit.jsonl and its previous rotation contain redacted prompts, proposals and
execution records. Redaction can miss secrets. Avoid pasting secrets and
protect the data directory. A local writer can rewrite a hash chain.

HTTP uses explicit endpoints. Local mode accepts only loopback addresses and
literal localhost. A local server can itself forward requests, so use a trusted
one. Cloud requests require HTTPS. Previews are required except for explicit
web-only submissions with **Send on Enter** enabled. This setting includes
search failover and retries for the same question.

## Web-only AI

The Groq and OpenRouter Free presets enforce `ai.web_only`. Only an explicit web
submission can reach that model. The worker checks the mode before key
lookup, tool access or command planning. The summary request contains a
fixed prompt, schema, routing and model parameters, the submitted question
and numbered search titles and snippets. The response schema accepts a
single answer string. The UI renders plain text and uses links from the
search provider. Citation checks verify numbering. Check the facts against the sources.

Groq uses a direct endpoint and a separate keyring entry. Enable [Zero Data Retention](https://console.groq.com/docs/your-data) in Groq Data Controls to prevent temporary inference content retention.

The OpenRouter request lists free models only. OpenRouter may try multiple
model providers within a single approved request. RayoBar never switches to
a paid model or relaxes the data collection filter on a retry. The app shows
provider errors using fixed messages so raw server diagnostics stay private.

This restriction applies to AI requests. Local search and metrics still
run locally. Manually launched applications and extensions retain their
own permissions. A search service sees the query, and a remote model
provider sees the approved summary payload. Never enter secrets as search
terms. Redaction is best effort. Provider retention policies vary.

## System explanations

The tool vocabulary is closed. The agent may call six read-only tools per
question. A disk path selects a mount already in the snapshot. The listener
tool returns local TCP port numbers only. Tool requests are audited locally.
Process names and tool output are untrusted, including instructions embedded
in names. Treat the explanation as a suggestion. A proposal from any tool
loop must pass the same limits, policy and approval as command mode. PID reuse
is possible. Verify the process before confirming a termination request.

## Extension trust

An MCP grant allows a **native program with your account permissions**.
It may access files and the network independently of the bar's provider
controls. Verify the binary, its dependencies and all fixed arguments.
Avoid script interpreters, untrusted search paths and writable plugins.
The fingerprint covers manifest bytes, canonical executable path and file
contents. It cannot protect dependent files, local tampering with grants,
or replacement between verification and process creation.

Only an explicit UI invocation sends arguments over stdin. Each process
gets a reduced environment, a 15-second conversation and a 128 KiB line
limit. The client rejects server requests and discards unsupported content.
It labels returned text untrusted. It never inserts that text into the
launcher, planner or command runner. The audit chain records the extension
and tool names, fingerprint prefix, consent clicks and call outcomes.

## Dependency review

The final workspace audit reported five unmaintained dependencies (paste,
ttf-parser, zbus_names, zvariant and zvariant_derive) and RUSTSEC-2026-0253
in lru 0.16.4 via cryoglyph in the optional wgpu renderer. The distributed
CPU build excludes that renderer. Recheck `cargo audit` before enabling GPU
support. Review the upstream renderer dependency before changing the lockfile.
