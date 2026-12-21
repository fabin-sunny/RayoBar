# Performance

Still to measure are release size, cold start, hidden and indexed
RSS, warm hotkey p95, and end-to-end latency with hardware,
renderer, sample count and measurement method. Compare CPU and GPU on the same
host before selecting a measured default.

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
