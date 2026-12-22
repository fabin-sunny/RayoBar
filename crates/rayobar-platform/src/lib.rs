//! Desktop-specific APIs live together so a missing integration can degrade to CLI control.
pub mod apps;
pub mod files;
#[cfg(feature = "desktop")]
pub mod hotkey;
pub mod ipc;
pub mod sensors;
pub mod single_instance;
#[cfg(feature = "desktop")]
pub mod window;

/// Keep listener diagnostics local and minimal. Return port numbers only, with
/// neither client addresses nor details about established connections.
pub fn listening_ports() -> Option<Vec<u16>> {
    #[cfg(windows)]
    use netstat2::iterate_sockets_info as enumerate;
    #[cfg(not(windows))]
    use netstat2::iterate_sockets_info_without_pids as enumerate;
    use netstat2::{AddressFamilyFlags as AF, ProtocolFlags, ProtocolSocketInfo, TcpState};
    let sockets = enumerate(AF::IPV4 | AF::IPV6, ProtocolFlags::TCP).ok()?;
    let mut ports: Vec<_> = sockets
        .flatten()
        .filter_map(|s| match s.protocol_socket_info {
            ProtocolSocketInfo::Tcp(t) if t.state == TcpState::Listen => Some(t.local_port),
            _ => None,
        })
        .take(256)
        .collect();
    ports.sort_unstable();
    ports.dedup();
    Some(ports)
}
#[cfg(feature = "desktop")]
pub mod autostart;
#[cfg(feature = "desktop")]
pub mod secrets;
#[cfg(feature = "desktop")]
pub fn notify(message: &str) {
    let _ = notify_rust::Notification::new()
        .summary("RayoBar")
        .body(message)
        .show();
}

#[cfg(windows)]
pub fn elevated() -> bool {
    // SAFETY: This reads membership of the current token and takes no pointers.
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(all(windows, feature = "ntfs"))]
pub mod ntfs;

/// Desktop shortcuts and login should never allocate a console. Reuse the
/// invoking terminal when one exists so CLI diagnostics remain visible.
#[cfg(windows)]
pub fn attach_parent_console() {
    use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
    // SAFETY: The special parent PID needs no pointer or owned handle.
    // Failing to find a parent console is normal for desktop launches.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
