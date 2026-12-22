//! Use logical sizes for DPI scaling and avoid desktop chrome and task-switcher entries.
use iced::{Point, Size, window};

pub fn settings(visible: bool, height: f32) -> window::Settings {
    let mut options = window::Settings {
        visible,
        size: Size::new(680., height),
        decorations: false,
        transparent: true,
        blur: true,
        icon: window::icon::from_rgba(
            include_bytes!("../../../../assets/icons/rayobar-64.rgba").to_vec(),
            64,
            64,
        )
        .ok(),
        resizable: false,
        position: window::Position::SpecificWith(|size, screen| {
            Point::new(
                ((screen.width - size.width) / 2.).max(0.),
                screen.height * 0.25,
            )
        }),
        level: window::Level::AlwaysOnTop,
        exit_on_close_request: false,
        ..Default::default()
    };
    #[cfg(windows)]
    {
        options.platform_specific.skip_taskbar = true;
    }
    #[cfg(target_os = "linux")]
    {
        options.platform_specific.application_id = "rayobar".into();
        options.platform_specific.override_redirect = true;
    }
    options
}

// Override-redirect bypasses the X11 window manager, including its usual focus and placement.
#[cfg(target_os = "linux")]
pub fn activate(raw: u64) -> Result<(), Box<dyn std::error::Error>> {
    use x11rb::{
        connection::Connection,
        protocol::{
            randr,
            xproto::{ConfigureWindowAux, ConnectionExt, InputFocus, StackMode},
        },
    };
    let (conn, screen) = x11rb::connect(None)?;
    let root = conn.setup().roots[screen].root;
    let window = u32::try_from(raw)?;
    // Opt in only when a compositor has advertised the KDE blur atom.
    // An empty region follows the entire window as its height changes.
    if let Ok(reply) = conn
        .intern_atom(true, b"_KDE_NET_WM_BLUR_BEHIND_REGION")?
        .reply()
        && reply.atom != 0
    {
        use x11rb::{
            protocol::xproto::{AtomEnum, PropMode},
            wrapper::ConnectionExt as _,
        };
        if let Ok(cookie) = conn.change_property32(
            PropMode::REPLACE,
            window,
            reply.atom,
            AtomEnum::CARDINAL,
            &[],
        ) {
            let _ = cookie.check();
        }
    }
    let geometry = conn.get_geometry(window)?.reply()?;
    let cursor = conn.query_pointer(root)?.reply()?;
    let mut changes = ConfigureWindowAux::new().stack_mode(StackMode::ABOVE);
    if let Ok(reply) = randr::get_monitors(&conn, root, true)?.reply()
        && let Some(m) = reply.monitors.iter().find(|m| {
            let dx = i32::from(cursor.root_x) - i32::from(m.x);
            let dy = i32::from(cursor.root_y) - i32::from(m.y);
            (0..i32::from(m.width)).contains(&dx) && (0..i32::from(m.height)).contains(&dy)
        })
    {
        changes = changes
            .x(i32::from(m.x) + i32::from(m.width.saturating_sub(geometry.width)) / 2)
            .y(i32::from(m.y) + i32::from(m.height) / 4);
    }
    conn.configure_window(window, &changes)?.check()?;
    conn.set_input_focus(InputFocus::POINTER_ROOT, window, x11rb::CURRENT_TIME)?
        .check()?;
    Ok(())
}

#[cfg(windows)]
pub fn activate(raw: u64) -> Result<(), Box<dyn std::error::Error>> {
    use windows_sys::Win32::{
        Foundation::{HWND, POINT, RECT},
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint},
        UI::WindowsAndMessaging::{
            GetCursorPos, GetWindowRect, HWND_TOPMOST, SWP_ASYNCWINDOWPOS, SWP_NOSIZE,
            SetForegroundWindow, SetWindowPos,
        },
    };
    let hwnd = raw as HWND;
    let mut cursor = POINT::default();
    let mut rect = RECT::default();
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: HWND is the opaque ID supplied by winit for this persistent window.
    // Win32 validates handles. All output pointers refer to live, initialized stack storage.
    unsafe {
        // SAFETY: The attribute receives a live DWM enum and its exact byte
        // count. Older hosts can reject the backdrop without affecting focus.
        use windows_sys::Win32::Graphics::Dwm::{
            DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DwmSetWindowAttribute,
        };
        let backdrop = DWMSBT_TRANSIENTWINDOW;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            std::ptr::from_ref(&backdrop).cast(),
            std::mem::size_of_val(&backdrop) as u32,
        );
        if GetCursorPos(&mut cursor) != 0
            && GetWindowRect(hwnd, &mut rect) != 0
            && GetMonitorInfoW(
                MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST),
                &mut info,
            ) != 0
        {
            let r = info.rcWork;
            let x = r.left + (r.right - r.left - (rect.right - rect.left)) / 2;
            let y = r.top + (r.bottom - r.top) / 4;
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_ASYNCWINDOWPOS,
            );
        }
        if SetForegroundWindow(hwnd) == 0 {
            return Err(std::io::Error::other("foreground denied").into());
        }
    }
    Ok(())
}
