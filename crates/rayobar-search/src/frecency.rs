//! Keep only local successful launches. Frequency is capped and decays with time since use.
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
#[derive(Default, Deserialize, Serialize)]
pub struct History(HashMap<String, (u32, u64)>);
impl History {
    pub fn load(file: &Path) -> Self {
        fs::read(file)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }
    pub fn record(&mut self, path: String, file: &Path) -> std::io::Result<()> {
        let usage = self.0.entry(path).or_default();
        usage.0 = usage.0.saturating_add(1);
        usage.1 = now();
        self.0
            .retain(|_, (_, last)| now().saturating_sub(*last) < 90 * 86400);
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
            let temp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(&temp, &self.0)?;
            temp.persist(file)?;
        }
        Ok(())
    }
    pub fn boost(&self, path: &str) -> u64 {
        self.0.get(path).map_or(100, |(count, last)| {
            100 + u64::from((*count).min(20)) * 20 / (1 + now().saturating_sub(*last) / 86400)
        })
    }
}
