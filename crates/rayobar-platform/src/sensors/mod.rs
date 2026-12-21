//! Vendor data is optional. Preserve missing readings so the view never infers zero load.
#[cfg(target_os = "linux")]
mod linux_sysfs;
#[cfg(target_os = "linux")]
pub use linux_sysfs::*;
#[cfg(windows)]
mod windows_pdh;
#[cfg(windows)]
pub use windows_pdh::*;

#[derive(Default, Clone, Debug)]
pub struct Adapter {
    pub name: String,
    pub load: Option<f32>,
    pub used: Option<u64>,
    pub total: Option<u64>,
    pub temperature: Option<f32>,
}
