//! Keep the GPU backend alive across samples to preserve Windows PDH deltas.
//! NVML is loaded at runtime only in explicitly enabled builds.
use crate::Gpu;
#[cfg(feature = "nvidia")]
mod nvml;

#[derive(Default)]
pub struct Devices {
    #[cfg(windows)]
    native: Option<sysinfo::Gpus>,
    #[cfg(feature = "nvidia")]
    nvidia: std::cell::OnceCell<Option<nvml_wrapper::Nvml>>,
}

impl Devices {
    pub fn sample(&mut self) -> Vec<Gpu> {
        #[cfg(target_os = "linux")]
        let gpus: Vec<_> = rayobar_platform::sensors::adapters()
            .into_iter()
            .map(|g| Gpu {
                name: g.name,
                usage: g.load,
                used: g.used,
                total: g.total,
                temperature: g.temperature,
            })
            .collect();
        #[cfg(windows)]
        let gpus = {
            if self.native.is_none() {
                self.native = sysinfo::Gpus::new().ok();
            }
            let mut values = Vec::new();
            if let Some(devices) = &mut self.native {
                devices.refresh(true);
                let memory = rayobar_platform::sensors::gpu_memory();
                for d in devices.iter() {
                    values.push(Gpu {
                        name: d.model().or_else(|| d.vendor()).unwrap_or("GPU").into(),
                        usage: d.usage(),
                        used: if devices.len() == 1 { memory } else { None },
                        total: d.total_memory(),
                        temperature: None,
                    });
                }
                if devices.len() > 1 && memory.is_some() {
                    values.push(Gpu {
                        name: "All adapters".into(),
                        usage: None,
                        used: memory,
                        total: None,
                        temperature: None,
                    });
                }
            }
            values
        };
        #[cfg(feature = "nvidia")]
        if let Some(api) = self.nvidia.get_or_init(|| nvml_wrapper::Nvml::init().ok()) {
            let extra = nvml::sample(api);
            if !extra.is_empty() {
                return gpus
                    .into_iter()
                    .filter(|g| !g.name.to_ascii_lowercase().contains("nvidia"))
                    .chain(extra)
                    .collect();
            }
        }
        gpus
    }
}
