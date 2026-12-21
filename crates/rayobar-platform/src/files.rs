//! File indexing must yield to desktop work. Lower only the calling thread's priority,
//! since the UI shares this process. Never borrow bytes from a truncatable mapping.
pub use memmap2::Mmap;
use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

pub fn snapshot(path: &Path) -> io::Result<Mmap> {
    let mut file = File::open(path)?;
    if let Ok(map) = Mmap::map_if_safe(&file) {
        return Ok(map);
    }
    // Ordinary files can be edited outside RayoBar. Snapshot those into anonymous pages.
    let len = usize::try_from(file.metadata()?.len()).map_err(io::Error::other)?;
    if !(8..=u32::MAX as usize).contains(&len) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut map = memmap2::MmapMut::map_anon(len)?;
    file.read_exact(&mut map)?;
    map.make_read_only()
}

#[cfg(target_os = "linux")]
pub fn low_priority() {
    // SAFETY: Linux accepts zero to select the current thread. No pointers cross the ABI.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        libc::syscall(libc::SYS_ioprio_set, 1, 0, 3 << 13);
    }
}

#[cfg(windows)]
pub fn low_priority() {
    use windows_sys::Win32::System::Threading::{
        GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_IDLE,
    };
    // SAFETY: The pseudo-handle is valid on this calling thread and needs no close.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_IDLE);
    }
}

#[cfg(target_os = "linux")]
pub fn remote_mounts() -> Vec<PathBuf> {
    std::fs::read_to_string("/proc/self/mountinfo")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (fields, spec) = line.split_once(" - ")?;
            let fs = spec.split_whitespace().next()?;
            if !matches!(
                fs,
                "nfs"
                    | "nfs4"
                    | "cifs"
                    | "smb3"
                    | "ceph"
                    | "9p"
                    | "davfs"
                    | "fuse.sshfs"
                    | "fuse.rclone"
                    | "fuse.gvfsd-fuse"
                    | "fuse.davfs"
            ) {
                return None;
            }
            Some(
                fields
                    .split_whitespace()
                    .nth(4)?
                    .replace("\\040", " ")
                    .into(),
            )
        })
        .collect()
}

#[cfg(windows)]
pub fn remote_mounts() -> Vec<PathBuf> {
    use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
    ('A'..='Z')
        .filter_map(|drive| {
            let root = format!("{drive}:\\");
            let wide: Vec<_> = root.encode_utf16().chain([0]).collect();
            // SAFETY: wide is NUL terminated and remains alive until the call returns.
            (unsafe { GetDriveTypeW(wide.as_ptr()) } == 4).then(|| PathBuf::from(root))
        })
        .collect()
}

pub fn hidden(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if path
            .symlink_metadata()
            .is_ok_and(|m| m.file_attributes() & 2 != 0)
        {
            return true;
        }
    }
    path.file_name()
        .is_some_and(|s| s.as_encoded_bytes().first() == Some(&b'.'))
}
