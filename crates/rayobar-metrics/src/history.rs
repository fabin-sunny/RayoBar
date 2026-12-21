//! Hold only a minute of overview values. Missing samples create gaps, never fake zeroes.
use crate::{Snapshot, percent};
use std::collections::VecDeque;

#[derive(Default)]
pub struct History(pub VecDeque<[Option<f32>; 5]>);

impl History {
    pub fn push(&mut self, s: &Snapshot) {
        if self.0.len() == 60 {
            self.0.pop_front();
        }
        let disk = s
            .disks
            .iter()
            .filter_map(|d| percent(d.used, d.total))
            .reduce(f32::max);
        let network = s
            .network
            .iter()
            .filter_map(|i| i.down.zip(i.up))
            .map(|(d, u)| d as f32 + u as f32)
            .reduce(|a, b| a + b);
        let gpu = s.gpus.iter().filter_map(|g| g.usage).reduce(f32::max);
        self.0
            .push_back([s.cpu, percent(s.memory.0, s.memory.1), disk, network, gpu]);
    }
}
