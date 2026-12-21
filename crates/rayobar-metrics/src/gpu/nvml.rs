//! A driver may disappear or reject individual queries. Retain any available fields.
use crate::Gpu;
use nvml_wrapper::{Nvml, enum_wrappers::device::TemperatureSensor};
pub fn sample(api: &Nvml) -> Vec<Gpu> {
    (0..api.device_count().unwrap_or_default())
        .filter_map(|i| {
            let dev = api.device_by_index(i).ok()?;
            let memory = dev.memory_info().ok();
            Some(Gpu {
                name: dev.name().unwrap_or_else(|_| "NVIDIA".into()),
                usage: dev.utilization_rates().ok().map(|r| r.gpu as f32),
                used: memory.as_ref().map(|m| m.used),
                total: memory.map(|m| m.total),
                temperature: dev
                    .temperature(TemperatureSensor::Gpu)
                    .ok()
                    .map(|t| t as f32),
            })
        })
        .collect()
}
