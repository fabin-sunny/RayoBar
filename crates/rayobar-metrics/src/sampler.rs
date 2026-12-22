//! One thread owns a long-lived System. Blocking on the control channel when hidden
//! eliminates idle polling. Time deltas are valid only within a continuous sample run.
use crate::{Disk, Interface, Panel, Process, Snapshot, gpu::Devices};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use sysinfo::{Components, Disks, Networks, ProcessRefreshKind, ProcessesToUpdate, System};

pub trait Source {
    fn sample(&mut self, panel: Panel, elapsed: Option<Duration>) -> Snapshot;
}

pub struct Live {
    system: Option<System>,
    disks: Option<Disks>,
    network: Option<Networks>,
    sensors: Option<Components>,
    gpu: Devices,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            system: System::new().ok(),
            disks: Disks::new().ok(),
            network: Networks::new().ok(),
            sensors: Components::new().ok(),
            gpu: Devices::default(),
        }
    }
}

impl Source for Live {
    fn sample(&mut self, panel: Panel, elapsed: Option<Duration>) -> Snapshot {
        let mut s = Snapshot::default();
        let overview = panel == Panel::Overview;
        let rate = |bytes: u64| {
            elapsed
                .filter(|dt| !dt.is_zero())
                .map(|dt| (bytes as f64 / dt.as_secs_f64()) as u64)
        };
        if let Some(system) = &mut self.system {
            if overview || panel == Panel::Cores {
                system.refresh_cpu_all();
                s.cpu = elapsed.map(|_| system.global_cpu_usage());
                s.cores = system
                    .cpus()
                    .iter()
                    .map(|c| (c.usage(), c.frequency()))
                    .collect();
            }
            if overview {
                system.refresh_memory();
                s.memory = (system.used_memory(), system.total_memory());
                s.swap = (system.used_swap(), system.total_swap());
                s.uptime = System::uptime().ok();
                s.load = System::load_average()
                    .ok()
                    .map(|l| [l.one, l.five, l.fifteen]);
            }
            if overview || panel == Panel::Processes {
                system.refresh_processes_specifics(
                    ProcessesToUpdate::All,
                    true,
                    ProcessRefreshKind::nothing()
                        .with_cpu()
                        .with_memory()
                        .with_disk_usage()
                        .without_tasks(),
                );
                s.processes = system
                    .processes()
                    .iter()
                    .map(|(pid, p)| {
                        let io = p.disk_usage();
                        Process {
                            pid: pid.as_u32(),
                            name: p.name().to_string_lossy().into_owned(),
                            cpu: elapsed.map(|_| p.cpu_usage()),
                            memory: p.memory(),
                            io: rate(io.read_bytes.saturating_add(io.written_bytes)),
                            network: None,
                        }
                    })
                    .collect();
                s.processes.sort_unstable_by(|a, b| {
                    b.cpu
                        .partial_cmp(&a.cpu)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then_with(|| b.memory.cmp(&a.memory))
                });
                if overview {
                    s.processes.truncate(8);
                }
            }
        }
        if (overview || panel == Panel::Disks)
            && let Some(disks) = &mut self.disks
        {
            disks.refresh(true);
            s.disks = disks
                .iter()
                .map(|d| {
                    let io = d.usage();
                    Disk {
                        mount: d.mount_point().display().to_string(),
                        used: d.total_space().saturating_sub(d.available_space()),
                        total: d.total_space(),
                        read: rate(io.read_bytes),
                        write: rate(io.written_bytes),
                    }
                })
                .collect();
        }
        if (overview || panel == Panel::Network)
            && let Some(interfaces) = &mut self.network
        {
            interfaces.refresh(true);
            s.network = interfaces
                .iter()
                .map(|(name, data)| Interface {
                    name: name.to_string_lossy().into_owned(),
                    down: rate(data.received()),
                    up: rate(data.transmitted()),
                })
                .collect();
            s.network.sort_by(|a, b| a.name.cmp(&b.name));
        }
        if overview || panel == Panel::Sensors {
            s.battery = rayobar_platform::sensors::battery();
            if let Some(sensors) = &mut self.sensors {
                sensors.refresh(true);
                s.sensors = sensors
                    .iter()
                    .map(|v| (v.label().to_owned(), v.temperature()))
                    .collect();
            }
        }
        if overview || panel == Panel::Gpu {
            s.gpus = self.gpu.sample();
        }
        s
    }
}

#[derive(Clone)]
pub struct Monitor(mpsc::Sender<Request>);
enum Request {
    Display(Option<Panel>),
    Read(Panel, tokio::sync::oneshot::Sender<Snapshot>),
}
impl Monitor {
    pub fn start(
        options: rayobar_core::config::Metrics,
        notify: fn(&str),
        emit: impl Fn(Panel, Arc<Snapshot>) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("rayobar-metrics".into())
            .spawn(move || {
                let mut live = None;
                let mut clock = Clock::default();
                let mut active = None;
                let mut alerts = crate::alerts::Alerts::default();
                let mut last = Instant::now();
                loop {
                    if options.alerts && last.elapsed() >= Duration::from_secs(10) {
                        let source = live.get_or_insert_with(Live::default);
                        let mut sample = source.sample(Panel::Disks, None);
                        sample.sensors = source.sample(Panel::Sensors, None).sensors;
                        if let Some(system) = &mut source.system {
                            system.refresh_memory();
                            sample.memory = (system.used_memory(), system.total_memory());
                        }
                        last = Instant::now();
                        for message in alerts.check(&sample, &options.thresholds, last) {
                            notify(message);
                        }
                    }
                    let next = if active.is_some() || options.alerts {
                        match rx.recv_timeout(if active.is_some() {
                            Duration::from_secs(1)
                        } else {
                            Duration::from_secs(10).saturating_sub(last.elapsed())
                        }) {
                            Ok(value) => value,
                            Err(mpsc::RecvTimeoutError::Timeout) => Request::Display(active),
                            Err(mpsc::RecvTimeoutError::Disconnected) => return,
                        }
                    } else if let Ok(value) = rx.recv() {
                        value
                    } else {
                        return;
                    };
                    active = match next {
                        Request::Read(panel, reply) => {
                            if !reply.is_closed() {
                                let source = live.get_or_insert_with(Live::default);
                                clock.tick(source, panel, Instant::now());
                                std::thread::sleep(Duration::from_millis(350));
                                let _ = reply.send(clock.tick(source, panel, Instant::now()));
                                clock = Clock::default();
                            }
                            continue;
                        }
                        Request::Display(panel) => panel,
                    };
                    if let Some(panel) = active {
                        let source = live.get_or_insert_with(Live::default);
                        let sample = clock.tick(source, panel, Instant::now());
                        emit(panel, Arc::new(sample));
                    } else {
                        clock = Clock::default();
                    }
                }
            })?;
        Ok(Self(tx))
    }

    pub fn display(&self, panel: Option<Panel>) {
        let _ = self.0.send(Request::Display(panel));
    }

    /// One-shot reads share the sampler and never enable periodic refresh.
    pub async fn read(&self, panel: Panel) -> Option<Snapshot> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        self.0.send(Request::Read(panel, tx)).ok()?;
        rx.await.ok()
    }
}

#[derive(Default)]
struct Clock(Option<(Panel, Instant)>);
impl Clock {
    fn tick(&mut self, source: &mut impl Source, panel: Panel, now: Instant) -> Snapshot {
        let previous = self.0.replace((panel, now));
        let dt = previous
            .filter(|(p, _)| *p == panel)
            .map(|(_, t)| now.duration_since(t));
        source.sample(panel, dt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::History;
    struct Fake;
    impl Source for Fake {
        fn sample(&mut self, _: Panel, dt: Option<Duration>) -> Snapshot {
            Snapshot {
                cpu: dt.map(|d| d.as_secs_f32() * 20.),
                ..Default::default()
            }
        }
    }
    #[test]
    fn rates_reset_and_history_is_bounded() {
        let mut clock = Clock::default();
        let mut h = History::default();
        let t = Instant::now();
        for i in 0..65 {
            let sample = clock.tick(&mut Fake, Panel::Overview, t + Duration::from_secs(i));
            assert_eq!(sample.cpu, (i != 0).then_some(20.));
            h.push(&sample);
        }
        assert_eq!(h.0.len(), 60);
        assert_eq!(h.0[0][4], None);
        assert_eq!(
            clock
                .tick(&mut Fake, Panel::Cores, t + Duration::from_secs(65))
                .cpu,
            None
        );
    }
}
