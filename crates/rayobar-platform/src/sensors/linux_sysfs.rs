//! DRM cards expose different subsets of the AMD and Intel hwmon attributes.
use super::Adapter;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn entries(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}
fn read(path: PathBuf) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_owned())
}
pub fn battery() -> Option<u8> {
    entries(Path::new("/sys/class/power_supply")).find_map(|p| {
        if read(p.join("type"))?.as_str() != "Battery" {
            return None;
        }
        read(p.join("capacity"))?.parse().ok()
    })
}
pub fn adapters() -> Vec<Adapter> {
    entries(Path::new("/sys/class/drm"))
        .filter_map(|p| {
            let card = p.file_name()?.to_str()?;
            card.strip_prefix("card")?.parse::<u32>().ok()?;
            let dev = p.join("device");
            let vendor = match read(dev.join("vendor"))?.as_str() {
                "0x1002" => "AMD",
                "0x8086" => "Intel",
                "0x10de" => "NVIDIA",
                _ => "GPU",
            };
            Some(Adapter {
                name: format!("{vendor} {card}"),
                load: read(dev.join("gpu_busy_percent")).and_then(|s| s.parse().ok()),
                used: read(dev.join("mem_info_vram_used")).and_then(|s| s.parse().ok()),
                total: read(dev.join("mem_info_vram_total")).and_then(|s| s.parse().ok()),
                temperature: entries(&dev.join("hwmon"))
                    .find_map(|p| read(p.join("temp1_input"))?.parse::<f32>().ok())
                    .map(|t| t / 1000.),
            })
        })
        .collect()
}
