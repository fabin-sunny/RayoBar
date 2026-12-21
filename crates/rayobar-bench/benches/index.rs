//! Compare identical prefix queries over the same generated paths and result limit.
//! Postings use the rarest query trigram, then verify the candidate against the full prefix.
use criterion::{Criterion, criterion_group, criterion_main};
use rayobar_search::index::store::{Store, name};
use std::{collections::BTreeMap, hint::black_box, time::Duration};

fn compare(c: &mut Criterion) {
    if let Err(e) = run(c) {
        panic!("benchmark failed: {e}");
    }
}
fn run(c: &mut Criterion) -> Result<(), Box<dyn std::error::Error>> {
    let tmp = tempfile::tempdir()?;
    for size in [100_000, 1_000_000] {
        let started = std::time::Instant::now();
        let paths = (0..size)
            .map(|i| {
                (
                    format!(
                        "group{}{}record-{i:07}.txt",
                        i % 100,
                        std::path::MAIN_SEPARATOR
                    ),
                    false,
                )
            })
            .collect();
        let index = Store::build(&tmp.path().join("index"), 0, paths)?;
        eprintln!("sorted {size} built in {:?}", started.elapsed());
        let files: Vec<_> = index.iter().map(|(path, _)| name(path)).collect();
        let start = std::time::Instant::now();
        let mut grams: BTreeMap<[u8; 3], Vec<u32>> = BTreeMap::new();
        for (i, file) in files.iter().enumerate() {
            for triple in file.as_bytes().windows(3) {
                let list = grams.entry([triple[0], triple[1], triple[2]]).or_default();
                if list.last() != Some(&(i as u32)) {
                    list.push(i as u32);
                }
            }
        }
        let fst = fst::Map::from_iter(grams.keys().enumerate().map(|(i, k)| (*k, i as u64)))?;
        let postings: Vec<_> = grams.into_values().collect();
        eprintln!(
            "additional FST {size} built in {:?}, {} postings bytes",
            start.elapsed(),
            postings.iter().map(|v| v.len() * 4).sum::<usize>()
        );
        let query = if size == 100_000 {
            "record-008765"
        } else {
            "record-087654"
        };
        let sorted = |q: &str| index.prefix(q).take(8).count();
        let trigram = |q: &str| {
            q.as_bytes()
                .windows(3)
                .filter_map(|key| fst.get(key))
                .map(|id| &postings[id as usize])
                .min_by_key(|v| v.len())
                .into_iter()
                .flatten()
                .filter(|id| files[**id as usize].starts_with(q))
                .take(8)
                .count()
        };
        assert_eq!(sorted(query), 8);
        assert_eq!(trigram(query), 8);
        c.bench_function(&format!("sorted prefix {size}"), |b| {
            b.iter(|| sorted(black_box(query)))
        });
        c.bench_function(&format!("fst trigram {size}"), |b| {
            b.iter(|| trigram(black_box(query)))
        });
        let snapshot = rayobar_search::index::Index {
            base: Some(std::sync::Arc::new(index)),
            ..Default::default()
        };
        let usage = rayobar_search::frecency::History::default();
        for quick in [true, false] {
            let stage = if quick { "first ranked" } else { "full scan" };
            c.bench_function(&format!("{stage} {size}"), |b| {
                b.iter(|| {
                    rayobar_search::rank::search(
                        black_box(query),
                        &snapshot,
                        &[],
                        &usage,
                        quick,
                        || false,
                    )
                })
            });
        }
    }
    Ok(())
}
criterion_group! {name=benches; config=Criterion::default().sample_size(20).warm_up_time(Duration::from_millis(500)).measurement_time(Duration::from_secs(2)); targets=compare}
criterion_main!(benches);
