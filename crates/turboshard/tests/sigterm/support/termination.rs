//! A shard stopped by SIGTERM.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::{Alive, CaseError, Running, SleepyWorkspace, Slow};

/// How long the slow task may take to start.
const STARTING: Duration = Duration::from_secs(60);

/// A case: one task asleep, then SIGTERM.
pub struct Termination(pub Slow);

impl Termination {
    /// The slow task's pid, read from its pipe once it writes it.
    fn started(pidfile: &Path) -> Result<Alive, CaseError> {
        let (sent, text) = channel();
        let path: PathBuf = pidfile.to_path_buf();
        std::thread::spawn(move || sent.send(fs::read_to_string(path)).ok());
        let read = text
            .recv_timeout(STARTING)
            .map_err(|_| CaseError::Wrong("no slow task started".into()))?;
        let pid = read?.trim().parse();
        pid.map(Alive).map_err(|_| CaseError::Wrong("pid".into()))
    }

    /// Runs with this task asleep, sends SIGTERM, and checks all stops.
    pub fn run(&self) -> Result<(), CaseError> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let pidfile = dir.path().join("slow.pid");
        let made = Command::new("mkfifo").arg(&pidfile).status()?;
        if !made.success() {
            return Err(CaseError::Wrong("mkfifo failed".into()));
        }
        SleepyWorkspace(self.0).write(&root, &pidfile)?;
        let shard = Running::start(&root)?;
        let slow = Self::started(&pidfile)?;
        shard.terminate()?;
        if slow.is() {
            return Err(CaseError::Wrong("the slow task survived".into()));
        }
        Ok(())
    }
}
