//! A closed vocabulary avoids arbitrary file reads or OS commands. A path selects
//! an existing mount from the snapshot. It is never opened on behalf of the model.
use crate::Error;
use rayobar_metrics::{Monitor, Panel};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
#[derive(Clone, Copy, Serialize, Deserialize, JsonSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Name {
    GetMetricsSnapshot,
    TopProcesses,
    DiskUsage,
    ListListeningPorts,
    UptimeAndLoad,
}
#[derive(Clone, Copy, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Cpu,
    Memory,
    Disk,
    Network,
}
#[derive(Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Call {
    pub name: Name,
    pub n: Option<u8>,
    pub by: Option<By>,
    pub path: Option<String>,
}
impl Call {
    pub fn valid(&self) -> bool {
        match self.name {
            Name::TopProcesses => {
                matches!(self.n, Some(1..=20)) && self.by.is_some() && self.path.is_none()
            }
            Name::DiskUsage => {
                self.path.as_ref().is_some_and(|s| {
                    s.len() < 1024
                        && Path::new(s).is_absolute()
                        && !Path::new(s)
                            .components()
                            .any(|c| c == std::path::Component::ParentDir)
                }) && self.n.is_none()
                    && self.by.is_none()
            }
            _ => self.n.is_none() && self.by.is_none() && self.path.is_none(),
        }
    }
}
pub trait Tools {
    fn read(&self, call: &Call) -> impl Future<Output = Result<Value, Error>> + Send;
}
pub struct Local {
    pub monitor: Monitor,
    pub data: PathBuf,
}
impl Tools for Local {
    async fn read(&self, call: &Call) -> Result<Value, Error> {
        if !call.valid() {
            return Err(Error::Schema);
        }
        let dir = self.data.clone();
        let event = json!({"read_only_tool":call});
        tokio::task::spawn_blocking(move || rayobar_exec::audit::append(&dir, event))
            .await
            .map_err(|_| Error::Unavailable)?
            .map_err(|_| Error::Unavailable)?;
        let sample = |panel| self.monitor.read(panel);
        use Name::*;
        Ok(match call.name {
            GetMetricsSnapshot => {
                let mut s = sample(Panel::Overview).await.ok_or(Error::Unavailable)?;
                s.cores.truncate(128);
                s.disks.truncate(32);
                s.sensors.truncate(32);
                s.network.truncate(32);
                json!(s)
            }
            UptimeAndLoad => {
                let s = sample(Panel::Overview).await.ok_or(Error::Unavailable)?;
                json!({"uptime_s":s.uptime,"load":s.load})
            }
            DiskUsage => {
                let p = Path::new(call.path.as_deref().ok_or(Error::Schema)?);
                let disks = sample(Panel::Disks).await.ok_or(Error::Unavailable)?.disks;
                json!(
                    disks
                        .iter()
                        .filter(|d| p.starts_with(&d.mount))
                        .max_by_key(|d| d.mount.len())
                )
            }
            TopProcesses => {
                let mut ps = sample(Panel::Processes)
                    .await
                    .ok_or(Error::Unavailable)?
                    .processes;
                use std::cmp::Reverse;
                match call.by.ok_or(Error::Schema)? {
                    By::Cpu => (),
                    By::Memory => ps.sort_by_key(|p| Reverse(p.memory)),
                    By::Disk => ps.sort_by_key(|p| Reverse(p.io)),
                    By::Network => return Ok(json!({"unavailable":"per-process network rates"})),
                }
                ps.truncate(usize::from(call.n.ok_or(Error::Schema)?));
                json!(ps)
            }
            ListListeningPorts => json!(
                tokio::task::spawn_blocking(rayobar_platform::listening_ports)
                    .await
                    .map_err(|_| Error::Unavailable)?
            ),
        })
    }
}
