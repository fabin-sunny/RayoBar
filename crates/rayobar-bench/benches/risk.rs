//! Measure classification separately so benchmark strings never reach a shell.
use criterion::{Criterion, criterion_group, criterion_main};
use rayobar_exec::{plan::Shell, risk::classify};
use std::{hint::black_box, path::Path};
fn compare(c: &mut Criterion) {
    for (shell, text) in [
        (Shell::Bash, "echo diagnostic && rm -rf /tmp/example"),
        (Shell::Powershell, "Get-Process | Sort-Object CPU"),
        (Shell::Cmd, "dir & del /s files"),
    ] {
        c.bench_function(&format!("classify {shell:?}"), |b| {
            b.iter(|| classify(shell, black_box(text), Path::new("/home/test")))
        });
    }
}
criterion_group!(benches, compare);
criterion_main!(benches);
