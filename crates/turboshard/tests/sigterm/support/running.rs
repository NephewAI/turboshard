//! A shard run by the real binary, whose output is read line by line.

use std::io::BufRead;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use assert_cmd::cargo::cargo_bin_cmd;

use super::CaseError;

/// How long a shard may outlive SIGTERM.
const LIMIT: Duration = Duration::from_secs(30);

/// How long the slow task may take to start.
const STARTING: Duration = Duration::from_secs(60);

/// The matrix entry of the workspace's four tasks.
fn entry() -> serde_json::Value {
    let ids = ["p0#build", "p0#test", "p1#build", "p1#test"];
    let tasks: serde_json::Map<_, _> = ids
        .map(|id| (format!("slow-{id}"), serde_json::json!({ "seconds": 1 })))
        .into_iter()
        .collect();
    serde_json::json!({
        "name": "linux 1/1 · test", "group": "default", "index": 1,
        "pool": "linux", "runs-on": "ubuntu-latest", "cpus": 2, "ram": 8,
        "concurrency": 2, "workers": 1, "seconds": 4,
        "needs": {}, "has": {}, "tasks": tasks,
    })
}

/// A shard running as a child process.
pub struct Running {
    /// The child.
    child: Child,
    /// Its output lines.
    lines: Receiver<String>,
}

impl Running {
    /// Starts `turboshard run` on the workspace's tasks, inputs in its env.
    pub fn start(root: &Path) -> Result<Self, CaseError> {
        let program = cargo_bin_cmd!("turboshard").get_program().to_owned();
        let mut child = Command::new(program)
            .env_remove("GITHUB_ACTIONS")
            .env("INPUT_COMMAND", "run")
            .env("INPUT_SHARD", serde_json::to_string(&entry())?)
            .env("GITHUB_WORKSPACE", root)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let (sender, lines) = channel();
        let out = child
            .stdout
            .take()
            .map(|out| Self::forward(out, sender.clone()));
        let err = child.stderr.take().map(|err| Self::forward(err, sender));
        out.zip(err)
            .ok_or_else(|| CaseError::Wrong("pipes".into()))?;
        Ok(Self { child, lines })
    }

    /// Sends each line of a pipe to the channel.
    fn forward(
        pipe: impl std::io::Read + Send + 'static,
        sender: Sender<String>,
    ) {
        std::thread::spawn(move || {
            let read =
                std::io::BufReader::new(pipe).lines().map_while(Result::ok);
            for line in read {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
    }

    /// Waits for an output line holding the marker, keeping what came before.
    pub fn wait_for(&self, marker: &str) -> Result<(), CaseError> {
        let mut seen = Vec::new();
        loop {
            let Ok(line) = self.lines.recv_timeout(STARTING) else {
                let said = format!("no slow task started: {seen:?}");
                return Err(CaseError::Wrong(said));
            };
            if line.contains(marker) {
                return Ok(());
            }
            seen.push(line);
        }
    }

    /// Sends SIGTERM, then waits for the child to exit within the limit.
    pub fn terminate(mut self) -> Result<(), CaseError> {
        let pid = i32::try_from(self.child.id())
            .map_err(|_| CaseError::Wrong("pid".into()))?;
        let pid = nix::unistd::Pid::from_raw(pid);
        nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGTERM)?;
        let (done, exited) = channel();
        std::thread::spawn(move || {
            done.send(self.child.wait()).ok();
        });
        let outlived = || CaseError::Wrong("outlived SIGTERM by 30 s".into());
        exited
            .recv_timeout(LIMIT)
            .map(|_| ())
            .map_err(|_| outlived())
    }
}
