//! A desktop name cannot establish protocol support. Inspect the actual registry before mapping.
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry,
};

struct Probe;
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Probe {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

pub fn supported() -> bool {
    let Ok(conn) = Connection::connect_to_env() else {
        return false;
    };
    registry_queue_init::<Probe>(&conn).is_ok_and(|(globals, _)| {
        globals.contents().with_list(|entries| {
            entries
                .iter()
                .any(|e| e.interface == "zwlr_layer_shell_v1" && e.version >= 4)
        })
    })
}
