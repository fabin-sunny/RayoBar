//! Enumerate the MFT, then reconcile file IDs touched during enumeration from
//! the existing USN journal. Only the separate helper links this feature.
use std::{collections::HashMap, path::PathBuf};
use usn_journal_rs::{journal::JournalIterOptions, path::PathResolver, volume::Volume};
pub fn snapshot(
    drive: char,
    accept: impl Fn(&std::path::Path) -> bool,
) -> Result<Vec<(PathBuf, bool)>, Box<dyn std::error::Error>> {
    let volume = Volume::from_drive_letter(drive)?;
    let journal = volume.journal();
    let start = journal.query()?;
    let mut files = HashMap::new();
    let resolver = PathResolver::new_with_cache(&volume);
    for entry in volume.mft().iter() {
        let item = entry?;
        if !item.is_reparse_point()
            && let Some(path) = resolver.resolve_path(&item)
            && accept(&path)
        {
            files.insert(item.fid, (path, item.is_dir()));
        }
    }
    let end = journal.query()?;
    if end.journal_id != start.journal_id || end.first_usn > start.next_usn {
        return Err("Journal changed during scan".into());
    }
    let options = JournalIterOptions::builder()
        .start_usn(start.next_usn)
        .wait_for_more(false)
        .build()?;
    let resolver = PathResolver::new(&volume);
    for event in journal.try_iter_with_options(options)? {
        let item = event?;
        if item.usn >= end.next_usn {
            break;
        }
        files.remove(&item.fid);
        if let Some(path) = resolver.resolve_path(&item)
            && accept(&path)
            && path
                .symlink_metadata()
                .is_ok_and(|m| m.is_dir() || m.is_file())
        {
            files.insert(item.fid, (path, item.is_dir()));
        }
    }
    Ok(files.into_values().collect())
}
