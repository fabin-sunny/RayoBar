# Performance


## P2 filename index

Measured on Fedora 44, AMD Ryzen 5 3400G, 5.7 GiB visible RAM, Rust 1.100.1.
Run `cargo bench -p rayobar-bench --bench index`. Criterion used 20 samples per
case, an optimized bench profile with eight codegen units and no LTO, and
synthetic numbered names under 100 directories. Other builds ran concurrently.
The table gives Criterion point estimates.

| Operation | 100,000 paths | 1,000,000 paths |
| --- | ---: | ---: |
| Sorted array, first eight prefix candidates | 1.43 µs | 1.64 µs |
| FST with trigram postings, same candidates | 1.75 µs | 21.78 µs |
| First seven ranked hits, selective prefix | 7.80 µs | 7.69 µs |
| Complete fuzzy ranking pass | 19.84 ms | 203.48 ms |

The first build including generation, sort, write and reopening took 57.22 ms
and 292.54 ms respectively. Constructing the alternative FST and postings from
the sorted names took another 74.45 ms and 607.75 ms. At a million entries
the posting IDs alone used 63,961,320 bytes. These are single build timings.

The sorted baseline wins this selective prefix workload. The trigram variant
uses the rarest posting then verifies full prefixes. A fuzzy query without a
prefix hit can still wait for a full scan, well above the 16 ms goal. These
in-process samples exclude application discovery, IPC, scheduling and painting.

## P3 sampler

Two fresh debug probe processes on the same host created one Live source and
sampled Panel::Overview five times, sleeping one second after each sample. The
first sample initialized deltas. Reading VmRSS from /proc/self/status after the
fifth sleep gave 3,476 KiB with sysinfo multithread disabled and 4,980 KiB
enabled. One run each, sampler only. Default to single-threaded refresh.

## P8 desktop measurements

On the same Fedora host, the same debug executable built with the optional
gpu feature ran twice on a separate 1160 × 840 Xwayland display. Each run
used new XDG directories, one empty root, no providers or alerts, disabled
focus-loss hiding and an unavailable session bus. The two rows are one run
each, with 25 warm Ctrl+Space cycles each. Other compilation was active.
Use these as machine-specific observations. They are sensitive to load.

| Backend | Cold map | Warm median | Warm p95 | Hidden RSS | CPU over 5 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| tiny-skia | 171 ms | 21 ms | 66 ms | 53,936 KiB | 0.20% |
| wgpu | 3,283 ms | 20 ms | 45 ms | 127,412 KiB | 0.00% |

Choose tiny-skia by default because startup and resident cost matter for
a mostly hidden launcher. The warm latency target was missed on this CPU
run. The wgpu process loaded both Radeon and software Vulkan drivers.
Adapter selection was not captured, so this measures the wgpu backend
without establishing which device rendered the surface.

Cold timing starts just before launching a new process. It does not flush the
OS page cache. Warm timing starts before invoking xdotool to send Ctrl+Space
with zero key delay. Timing ends at the first successful visible-window search
by PID and title. This includes subprocess and X11 scheduling overhead and
measures mapping, not completed paint. P95 is the 24th ordered time out of
25. CPU uses deltas of process user and system ticks divided by clock ticks
per second and a five-second interval. Zero means no ticks at this resolution.

A separate CPU-only debug process indexed 100,000 empty files in one flat
folder. names.idx was 3,888,911 bytes. Hidden RSS before trim was 68,352 KiB.
After a one-minute idle threshold RSS was 64,292 KiB. Both five-second samples
recorded zero ticks. The first post-trim hotkey mapped a new window in 31 ms
and a query found record-100000. The watcher and allocator retain memory.
A follow-up CPU-only debug run with an empty root under concurrent builds
measured a 2,056 ms cold map, 26 ms warm median, 66 ms p95 and 42,228 KiB RSS.

### Reproduce

On a Wayland desktop with Xwayland and xdotool installed, from the repository
root run the following. The script starts a private X server, creates temporary
config and cache directories, and sends input only to that server.

```sh
cargo build --locked --features gpu
scripts/measure_x11.sh target/debug/rayobar cpu
scripts/measure_x11.sh target/debug/rayobar gpu
cargo build --locked --release
scripts/measure_x11.sh target/release/rayobar cpu
```

For a resident already running, hide it and run `cargo xtask measure-rss`.
Supply the PID as a final argument when several instances exist.

### X11 wakeup change

The first release build at opt-level 3, before the X11 change, was 19,835,728
bytes. An empty-root run mapped cold in 184 ms. Hidden memory was 23,280 KiB
and CPU was 0.20% over five seconds. Warm median was 60 ms and p95 was 67 ms.

Inspection of global-hotkey 0.11.0 found an unconditional 50 ms sleep after
draining the X11 event queue. The Linux backend now waits for X11 socket
readiness with that same timeout. Two unpatched CPU-only debug runs measured
59 ms and 70 ms warm p95. The patched debug run measured 21 ms median and
26 ms p95, 49,268 KiB hidden and 0.20% CPU. Each used 25 cycles. During
compilation the patched debug cold map still took 1,983 ms. X11 measurements
do not establish latency on Windows or native Wayland.

For the pre-patch binary, changing only the final crate and LTO invocation
to `cargo rustc --release --locked -p rayobar-app --bin rayobar -- -Copt-level=s`
reduced size to 18,847,816 bytes. Dependencies retained their level 3 builds.
We keep the requested level 3 profile as the default.

## Final glass UI and MCP

The default level 3 release was 20,173,616 bytes on Linux, 173,616 bytes
above a decimal 20 MB. The x86-64 Windows GNU cross-build measured
12,921,344 bytes plus an optional 866,816-byte helper. These are executable
sizes before installer compression.

Three CPU-rendered Linux runs on the same host used the private Xwayland
script above. The first followed concurrent link jobs. None flushed the OS
page cache. The first cold map exceeded 400 ms. All three warm mapping
measurements were below the 50 ms target.

| Run | Cold map | Warm median | Warm p95 | Hidden RSS | CPU over 5 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| First | 650 ms | 25 ms | 28 ms | 23,672 KiB | 0.00% |
| Second | 56 ms | 26 ms | 29 ms | 23,584 KiB | 0.20% |
| Third | 63 ms | 26 ms | 29 ms | 24,032 KiB | 0.00% |

### Distributed Linux binary

For packaging, the final crate and fat LTO pass use `-Copt-level=s` and
the Debian 12 link libraries. Dependencies keep level 3. The resulting
executable was **19,156,016 bytes**. The highest versioned glibc import
was GLIBC_2.35. Help and configuration validation ran under the Debian
12 loader with its glibc and libgcc_s. The UI was measured on Fedora.

| Run | Cold map | Warm median | Warm p95 | Hidden RSS | CPU over 5 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| First | 55 ms | 26 ms | 29 ms | 23,060 KiB | 0.00% |
| Second | 46 ms | 26 ms | 29 ms | 23,316 KiB | 0.40% |

These runs used the unpacked binary with an empty search root. They
exclude AppImage mounting, first-run setup and full desktop indexing.

## Compact monochrome launcher

The updated package binaries measured 19,023,688 bytes on Linux and
12,785,152 bytes on Windows x86-64. Two Linux release runs of
`scripts/measure_x11.sh` measured the time to map a window on a private
Xwayland display. The run immediately after packaging exceeded the cold
start target. Neither run flushed the page cache.

| Run | Cold map | Warm median | Warm p95 | Hidden RSS | CPU over 5 s |
| --- | ---: | ---: | ---: | ---: | ---: |
| First | 1,382 ms | 25 ms | 29 ms | 22,808 KiB | 0.20% |
| Second | 64 ms | 26 ms | 28 ms | 22,752 KiB | 0.00% |

After timing, the script checks geometry and focus following Metrics and
Settings. Both runs reopened the 500 × 56 input at (330, 392) on the
1160 × 840 display. These checks cover X11 placement and the CLI fallback.
Native Windows behavior and the Wayland portal grant need desktop testing.

## Horizon

The Linux x86-64 build measures 19,037,896 bytes. The Windows x86-64
executable measures 12,798,976 bytes. A run of `scripts/measure_x11.sh` on
Fedora 44 immediately after packaging measured an 865 ms cold map, 27 ms
warm median and 30 ms warm p95 over 25 shortcut cycles. Hidden RSS was
22,700 KiB and CPU use averaged 0.20% of one core over five seconds.
Reopening after both panels restored the centered 500 × 56 field.
The desktop shortcut grant is separate from these private Xwayland checks.

## Compact web results

The Fedora 44 x86-64 binary measures 19,114,952 bytes. A private Xwayland
run immediately after packaging recorded a 669 ms cold map and 26 ms warm
median, with 28 ms p95 over 25 cycles. Hidden RSS measured 22,988 KiB and
CPU use averaged 0.20% of one core over five seconds. Settings and metrics
both returned to the focused 500 × 56 field. Search approval measured
584 × 226 and the web results panel measured 584 × 414.
