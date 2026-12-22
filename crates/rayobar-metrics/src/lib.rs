//! The sampler owns all OS state. Immutable snapshots are safe to display and can later
//! supply read-only explanation tools without exposing live process handles.
pub mod gpu;
pub mod history;
pub mod sampler;
pub use sampler::{Live, Monitor, Source};
use serde::Serialize;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    #[default]
    Overview,
    Cores,
    Disks,
    Network,
    Gpu,
    Sensors,
    Processes,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Snapshot {
    pub cpu: Option<f32>,
    pub cores: Vec<(f32, u64)>,
    pub memory: (u64, u64),
    pub swap: (u64, u64),
    pub disks: Vec<Disk>,
    pub network: Vec<Interface>,
    pub gpus: Vec<Gpu>,
    pub sensors: Vec<(String, Option<f32>)>,
    pub battery: Option<u8>,
    pub uptime: Option<u64>,
    pub load: Option<[f64; 3]>,
    pub processes: Vec<Process>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Disk {
    pub mount: String,
    pub used: u64,
    pub total: u64,
    pub read: Option<u64>,
    pub write: Option<u64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Interface {
    pub name: String,
    pub down: Option<u64>,
    pub up: Option<u64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Gpu {
    pub name: String,
    pub usage: Option<f32>,
    pub used: Option<u64>,
    pub total: Option<u64>,
    pub temperature: Option<f32>,
}
#[derive(Debug, Clone, Serialize)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub cpu: Option<f32>,
    pub memory: u64,
    pub io: Option<u64>,
    pub network: Option<u64>,
}

pub fn percent(used: u64, total: u64) -> Option<f32> {
    (total > 0).then(|| used as f32 * 100. / total as f32)
}
pub mod alerts;
