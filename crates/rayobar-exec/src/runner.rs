//! Sole shell launch boundary. Validate the immutable review before audit and again
//! immediately before spawn. Drain both pipes after the display limit to prevent deadlocks.
use crate::{
    Error,
    approval::Approval,
    audit, env_scrub,
    plan::{Review, Shell},
    policy::Policy,
    undo,
};
use command_group::{AsyncCommandGroup, AsyncGroupChild};
use std::{
    path::PathBuf,
    process::Stdio,
    time::{Duration, Instant},
};
use tokio::{
    io::AsyncReadExt,
    process::Command,
    sync::{Mutex, oneshot},
};

static RUNNING: Mutex<()> = Mutex::const_new(());
pub const OUTPUT_LIMIT: usize = 1024 * 1024;

#[derive(Clone)]
pub struct Runner {
    pub policy: Policy,
    pub data: PathBuf,
    pub home: PathBuf,
    pub timeout: Duration,
    pub enabled: bool,
}
#[derive(Clone, Debug)]
pub struct Report {
    pub code: Option<i32>,
    pub truncated: bool,
    pub undo: Option<&'static str>,
}

fn command(shell: Shell, raw: &str) -> Result<Command, Error> {
    let (program, args): (&str, &[&str]) = match shell {
        #[cfg(unix)]
        Shell::Bash => ("/bin/bash", &["--noprofile", "--norc", "-c"]),
        #[cfg(unix)]
        Shell::Sh => ("/bin/sh", &["-c"]),
        #[cfg(unix)]
        Shell::Zsh => ("/bin/zsh", &["-f", "-c"]),
        #[cfg(unix)]
        Shell::Fish => ("/usr/bin/fish", &["--no-config", "-c"]),
        #[cfg(windows)]
        Shell::Cmd => ("cmd.exe", &["/D", "/S", "/C"]),
        #[cfg(windows)]
        Shell::Powershell => (
            "powershell.exe",
            &["-NoLogo", "-NoProfile", "-NonInteractive", "-Command"],
        ),
        _ => return Err(Error::Unsupported),
    };
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    if shell == Shell::Cmd {
        cmd.raw_arg(format!("\"{raw}\""));
    } else {
        cmd.arg(raw);
    }
    #[cfg(unix)]
    cmd.arg(raw);
    env_scrub::scrub(&mut cmd);
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    Ok(cmd)
}

pub(crate) struct Child(pub(crate) AsyncGroupChild);
impl Drop for Child {
    fn drop(&mut self) {
        if self.0.id().is_some() {
            let _ = self.0.start_kill();
        }
    }
}

impl Runner {
    pub async fn run(
        &self,
        review: Review,
        token: Option<Approval>,
        cancel: oneshot::Receiver<()>,
        output: impl FnMut(bool, &[u8]),
    ) -> Result<Report, Error> {
        let token = token.ok_or(Error::Approval)?;
        token.verify(&review)?;
        if !self.enabled || self.home != review.cwd {
            return Err(Error::Denied);
        }
        self.policy.check(review.risk()?)?;
        let _lock = RUNNING.try_lock().map_err(|_| Error::Busy)?;
        let log = |status: &'static str, code, ms| {
            let data = self.data.clone();
            let r = review.clone();
            tokio::task::spawn_blocking(move || audit::record(&data, &r, status, code, ms))
        };
        log("approved", None, 0).await.map_err(|_| Error::Audit)??;
        let start = Instant::now();
        let result = self.execute(&review, token, cancel, output).await;
        let status = match &result {
            Ok(_) => "exited",
            Err(Error::Cancelled) => "cancelled",
            Err(Error::Timeout) => "timeout",
            Err(_) => "refused or failed",
        };
        log(
            status,
            result.as_ref().ok().and_then(|r| r.code),
            start.elapsed().as_millis() as u64,
        )
        .await
        .map_err(|_| Error::Audit)??;
        result
    }

    async fn execute(
        &self,
        review: &Review,
        token: Approval,
        mut cancel: oneshot::Receiver<()>,
        mut output: impl FnMut(bool, &[u8]),
    ) -> Result<Report, Error> {
        let mut cmd = command(review.plan.shell, review.command()?)?;
        cmd.current_dir(&review.cwd);
        token.verify(review)?;
        if !matches!(cancel.try_recv(), Err(oneshot::error::TryRecvError::Empty)) {
            return Err(Error::Cancelled);
        }
        let mut child = Child(cmd.group().kill_on_drop(true).spawn()?);
        let mut stdout = child.0.inner().stdout.take().ok_or(Error::Invalid)?;
        let mut stderr = child.0.inner().stderr.take().ok_or(Error::Invalid)?;
        let mut left = OUTPUT_LIMIT;
        let mut truncated = false;
        let drain = async {
            let (mut out, mut err) = ([0; 8192], [0; 8192]);
            let (mut open_out, mut open_err) = (true, true);
            while open_out || open_err {
                let (is_err, chunk) = tokio::select! {
                    n=stdout.read(&mut out),if open_out=>{let n=n?;open_out=n>0;(false,&out[..n])}
                    n=stderr.read(&mut err),if open_err=>{let n=n?;open_err=n>0;(true,&err[..n])}
                };
                let n = chunk.len().min(left);
                if n > 0 {
                    output(is_err, &chunk[..n]);
                }
                truncated |= n < chunk.len();
                left -= n;
            }
            child.0.wait().await
        };
        let result = tokio::select! {
            biased;
            _=&mut cancel=>Err(Error::Cancelled),
            _=tokio::time::sleep(self.timeout)=>Err(Error::Timeout),
            status=drain=>status.map_err(Error::Io)
        };
        if result.is_err() {
            let _ = child.0.start_kill();
            let _ = tokio::time::timeout(Duration::from_secs(2), child.0.wait()).await;
        }
        let status = result?;
        Ok(Report {
            code: status.code(),
            truncated,
            undo: if status.success() {
                undo::hint(review)
            } else {
                None
            },
        })
    }
}
