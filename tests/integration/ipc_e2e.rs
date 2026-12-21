//! Test the real OS transport with an isolated address and no desktop or network service.
use rayobar_core::events::{Intent, Mode};
use rayobar_platform::{ipc, single_instance};

#[test]
fn duplicate_bind_and_roundtrip() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let name = format!("rayobar-test-{}", std::process::id());
            let listener = single_instance::bind(&name).unwrap();
            assert!(single_instance::bind(&name).is_err());
            let (tx, mut rx) = tokio::sync::mpsc::channel(8);
            let task = tokio::spawn(ipc::serve(listener, tx));
            for intent in [
                Intent::Toggle,
                Intent::Show(Some(Mode::Metrics)),
                Intent::Quit,
            ] {
                ipc::send(&name, intent).await.unwrap();
                assert_eq!(rx.recv().await, Some(intent));
            }
            task.abort();
        });
}
