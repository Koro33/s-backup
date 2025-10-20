use crate::error::BackupError;

use std::ffi::OsStr;
use tokio::{
    io::{AsyncBufReadExt as _, BufReader},
    process::Command,
};
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};

pub async fn rclone_process<S>(
    args: &[S],
    cancel_token: CancellationToken,
) -> Result<(), BackupError>
where
    S: AsRef<OsStr>,
{
    let mut cmd = Command::new("rclone");
    cmd.args(args);
    cmd.kill_on_drop(true);

    cmd.stdin(std::process::Stdio::piped());
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());

    debug!("spawning rclone command: {:?}", cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| BackupError::Rclone(format!("failed to spawn rclone command: {}", e)))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| BackupError::Rclone("failed to get rclone command stdout".to_string()))?;
    let mut stdout_reader = BufReader::new(stdout).lines();
    tokio::spawn(async move {
        while let Some(line) = stdout_reader.next_line().await.unwrap() {
            info!("{}", line);
        }
    });

    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| BackupError::Rclone("failed to get rclone command stderr".to_string()))?;
    let mut stderr_reader = BufReader::new(stderr).lines();
    tokio::spawn(async move {
        while let Some(line) = stderr_reader.next_line().await.unwrap() {
            warn!("{}", line);
        }
    });

    tokio::select! {
        _ = cancel_token.cancelled() => {
            child.kill().await.ok();
        },
        status = child.wait() => {
            let status = status.expect("failed to wait on child");
            if !status.success() {
            return Err(BackupError::Rclone(format!(
                "rclone command failed with status: {}",
                status
            )));
        }
        },
    }

    debug!("rclone command finished successfully");

    Ok(())
}
