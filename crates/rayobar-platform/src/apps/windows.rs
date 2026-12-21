//! Start Menu shortcuts and current-user package entries require no elevated service.
use super::Application;
use std::{
    env,
    path::{Path, PathBuf},
};
use windows::{
    Management::Deployment::PackageManager,
    Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize, RoUninitialize},
};

pub fn discover(_: &Path) -> Vec<Application> {
    let mut apps = Vec::new();
    for base in ["APPDATA", "ProgramData"]
        .into_iter()
        .filter_map(env::var_os)
    {
        let menu = PathBuf::from(base).join(r"Microsoft\Windows\Start Menu\Programs");
        for entry in ignore::Walk::new(menu).flatten() {
            let path = entry.into_path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
                && let Some(name) = path.file_stem().and_then(|n| n.to_str())
            {
                apps.push(Application {
                    name: name.to_owned(),
                    target: path,
                    exec: None,
                    icon: None,
                });
            }
        }
    }
    // SAFETY: This worker calls RoUninitialize on the same thread after all WinRT objects drop.
    if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok() {
        if let Ok(packages) =
            PackageManager::new().and_then(|m| m.FindPackagesByUserSecurityId(&Default::default()))
        {
            for package in packages {
                let Ok(entries) = package.GetAppListEntries() else {
                    continue;
                };
                for item in entries {
                    if let (Ok(id), Ok(name)) = (
                        item.AppUserModelId(),
                        item.DisplayInfo().and_then(|d| d.DisplayName()),
                    ) {
                        apps.push(Application {
                            name: String::from_utf16_lossy(&name),
                            target: format!(r"shell:AppsFolder\{}", String::from_utf16_lossy(&id))
                                .into(),
                            icon: None,
                            exec: None,
                        });
                    }
                }
            }
        }
        // SAFETY: Balances the successful initialization above.
        unsafe {
            RoUninitialize();
        }
    }
    apps
}
