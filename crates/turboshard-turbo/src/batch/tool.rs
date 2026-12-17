//! Runs a batch's command and stops its whole process group when dropped.

use std::io;
use std::path::Path;
use std::process::Stdio;

use nix::sys::signal::{Signal, killpg};
use nix::unistd::Pid;
use tokio::process::Command;

/// What a finished batch command left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolRun {
    /// The exit code, or `None` when a signal ended it.
    pub(crate) exit: Option<i32>,
    /// Everything it wrote to standard output.
    pub(crate) stdout: String,
}

/// Kills a process group when dropped while armed.
struct GroupKill(Option<Pid>);

impl Drop for GroupKill {
    fn drop(&mut self) {
        let kill = |group| killpg(group, Signal::SIGKILL).unwrap_or_default();
        self.0.into_iter().for_each(kill);
    }
}

/// Runs the shell command `text` from `root` with exactly `env` in its own
/// process group, and gives the error when it cannot start or be waited on.
/// Dropping the future kills the command's whole group.
pub(crate) async fn run_tool_command(
    text: &str,
    root: &Path,
    env: impl IntoIterator<Item = (String, String)>,
) -> io::Result<ToolRun> {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(text)
        .current_dir(root)
        .env_clear()
        .envs(env);
    command.stdin(Stdio::null()).stdout(Stdio::piped());
    command.process_group(0).kill_on_drop(true);
    let child = command.spawn()?;
    let pid = child.id().and_then(|id| i32::try_from(id).ok());
    let mut group = GroupKill(pid.map(Pid::from_raw));
    let output = child.wait_with_output().await?;
    group.0 = None;
    Ok(ToolRun {
        exit: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
    })
}
