//! One byte per connection bounds parsing and excludes prompts, paths and arbitrary commands.
//! A short deadline stops a stalled client from holding the listener indefinitely.
use interprocess::local_socket::{
    GenericNamespaced,
    tokio::{Listener, Stream, prelude::*},
};
use rayobar_core::events::{Intent, Mode};
use std::{io, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::mpsc::Sender,
    time::timeout,
};

const CODES: &[Intent] = &[
    Intent::Toggle,
    Intent::Quit,
    Intent::Show(None),
    Intent::Show(Some(Mode::Search)),
    Intent::Show(Some(Mode::Command)),
    Intent::Show(Some(Mode::Web)),
    Intent::Show(Some(Mode::Metrics)),
    Intent::Show(Some(Mode::Explain)),
];

#[cfg(target_os = "linux")]
fn check_peer(stream: &Stream) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let uid = std::fs::metadata("/proc/self")?.uid();
    if stream.peer_creds()?.euid() != Some(uid) {
        return Err(io::ErrorKind::PermissionDenied.into());
    }
    Ok(())
}

pub async fn send(name: &str, intent: Intent) -> io::Result<()> {
    let code = CODES
        .iter()
        .position(|v| *v == intent)
        .ok_or(io::ErrorKind::InvalidInput)? as u8;
    timeout(Duration::from_secs(2), async {
        let mut s = Stream::connect(name.to_ns_name::<GenericNamespaced>()?).await?;
        #[cfg(target_os = "linux")]
        check_peer(&s)?;
        s.write_u8(code).await?;
        if s.read_u8().await? != code {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(())
    })
    .await?
}

async fn dispatch(mut s: Stream, tx: &Sender<Intent>) -> io::Result<()> {
    #[cfg(target_os = "linux")]
    check_peer(&s)?;
    let code = s.read_u8().await?;
    let intent = CODES
        .get(usize::from(code))
        .ok_or(io::ErrorKind::InvalidInput)?;
    let slot = tx.reserve().await.map_err(|_| io::ErrorKind::BrokenPipe)?;
    s.write_u8(code).await?;
    slot.send(*intent);
    Ok(())
}

pub async fn serve(listener: Listener, tx: Sender<Intent>) -> io::Result<()> {
    loop {
        let s = listener.accept().await?;
        let _ = timeout(Duration::from_millis(300), dispatch(s, &tx)).await;
    }
}
