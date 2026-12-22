//! Track sustained memory pressure separately from instantaneous disk and CPU
//! temperature thresholds. Independent cooldowns keep repeated readings quiet.
use crate::{Snapshot, percent};
use rayobar_core::config::Thresholds;
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Alerts {
    high_since: Option<Instant>,
    fired: [Option<Instant>; 3],
}
impl Alerts {
    pub fn check(&mut self, s: &Snapshot, t: &Thresholds, now: Instant) -> Vec<&'static str> {
        let disk = s
            .disks
            .iter()
            .any(|d| percent(d.used, d.total).is_some_and(|p| p > t.disk as f32));
        let memory = if percent(s.memory.0, s.memory.1).is_some_and(|p| p > t.memory as f32) {
            now.duration_since(*self.high_since.get_or_insert(now)) >= Duration::from_secs(60)
        } else {
            self.high_since = None;
            false
        };
        let hot = s.sensors.iter().any(|(name, temp)| {
            let key = name.to_lowercase();
            ["cpu", "core", "package", "tctl", "tdie", "k10temp"]
                .iter()
                .any(|s| key.contains(s))
                && temp.is_some_and(|v| v > t.cpu_temp as f32)
        });
        let mut messages = vec![];
        for (i, (active, label)) in [
            (disk, "Low free disk space"),
            (memory, "Memory usage has stayed high for one minute"),
            (hot, "High CPU temperature"),
        ]
        .into_iter()
        .enumerate()
        {
            if active
                && self.fired[i]
                    .is_none_or(|then| now.duration_since(then) >= Duration::from_secs(900))
            {
                self.fired[i] = Some(now);
                messages.push(label);
            }
        }
        messages
    }
}
#[test]
fn sustained_and_cooled() {
    let mut a = Alerts::default();
    let start = Instant::now();
    let t = Thresholds {
        disk: 90,
        memory: 90,
        cpu_temp: 90,
    };
    let s = Snapshot {
        memory: (95, 100),
        ..Default::default()
    };
    for (time, count) in [(0, 0), (59, 0), (60, 1), (70, 0), (960, 1)] {
        assert_eq!(
            a.check(&s, &t, start + Duration::from_secs(time)).len(),
            count
        )
    }
}
