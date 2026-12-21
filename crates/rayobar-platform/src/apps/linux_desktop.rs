//! Honor localized names and XDG precedence. Let the desktop launcher expand Exec field codes.
use super::Application;
use freedesktop_desktop_entry::{
    DesktopEntry, Iter, current_desktop, default_paths, get_languages_from_env,
};
use std::{collections::HashSet, path::Path};

pub fn discover(home: &Path) -> Vec<Application> {
    let extra = [
        home.join(".local/share/flatpak/exports/share/applications"),
        "/var/lib/flatpak/exports/share/applications".into(),
        "/var/lib/snapd/desktop/applications".into(),
    ];
    let langs = get_languages_from_env();
    let desktop = current_desktop().unwrap_or_default();
    let mut ids = HashSet::new();
    Iter::new(default_paths().chain(extra))
        .filter_map(|path| {
            let entry = DesktopEntry::from_path(&path, Some(&langs)).ok()?;
            let matches = |v: Vec<&str>| {
                v.iter()
                    .any(|item| desktop.iter().any(|d| d.eq_ignore_ascii_case(item)))
            };
            if !ids.insert(entry.id().to_owned())
                || entry.hidden()
                || entry.no_display()
                || entry.type_() != Some("Application")
                || (entry.exec().is_none() && !entry.dbus_activatable())
                || entry.not_show_in().is_some_and(matches)
                || (!desktop.is_empty() && entry.only_show_in().is_some_and(|v| !matches(v)))
            {
                return None;
            }
            Some(Application {
                name: entry.name(&langs)?.into_owned(),
                target: path,
                icon: entry.icon().map(str::to_owned),
                exec: entry.exec().map(str::to_owned),
            })
        })
        .collect()
}
