//! The sole MCP spawn site consumes a verified capability. Tool arguments go
//! through JSON-RPC only. No query or tool result is interpolated into argv.
use crate::{env_scrub, runner::Child};
use command_group::AsyncCommandGroup;
use rayobar_mcp::{Authorized, Error};
use std::{process::Stdio, time::Duration};
use tokio::{process::Command, sync::oneshot, time::timeout};

pub async fn invoke(
    request: Authorized,
    mut cancel: oneshot::Receiver<()>,
) -> Result<String, Error> {
    let mut cmd = Command::new(request.executable());
    env_scrub::scrub(&mut cmd);
    cmd.args(request.args())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    if !matches!(cancel.try_recv(), Err(oneshot::error::TryRecvError::Empty)) {
        return Err(Error::Io(std::io::ErrorKind::Interrupted.into()));
    }
    let mut child = Child(cmd.group().kill_on_drop(true).spawn()?);
    let output = child.0.inner().stdout.take().ok_or(Error::Protocol)?;
    let input = child.0.inner().stdin.take().ok_or(Error::Protocol)?;
    let call = rayobar_mcp::client::call(output, input, request.tool(), request.arguments());
    let result = tokio::select! {
        biased;
        _=cancel=>Err(Error::Io(std::io::ErrorKind::Interrupted.into())),
        r=timeout(Duration::from_secs(15),call)=>r.unwrap_or_else(|_|Err(Error::Io(std::io::ErrorKind::TimedOut.into())))
    };
    let _ = child.0.start_kill();
    let _ = timeout(Duration::from_secs(2), child.0.wait()).await;
    result
}
