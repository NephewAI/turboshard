//! A shard stopped by SIGTERM.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::{AliveProcess, CaseError, RunningShard, SleepyWorkspace, SlowTask};

/// How long the slow task may take to start.
const STARTING: Duration = Duration::from_secs(60);

/// A case: one task asleep, then SIGTERM.
pub struct TerminationCase(pub SlowTask);

impl TerminationCase {
    /// The slow task's pid, read from its pipe once it writes it.
    fn start_alive(pidfile: &Path) -> Result<AliveProcess, CaseError> {
        let (sent, text) = channel();
        let path: PathBuf = pidfile.to_path_buf();
        std::thread::spawn(move || sent.send(fs::read_to_string(path)).ok());
        let read = text
            .recv_timeout(STARTING)
            .map_err(|_| CaseError::Wrong("no slow task started".into()))?;
        let pid = read?.trim().parse();
        pid.map(AliveProcess)
            .map_err(|_| CaseError::Wrong("pid".into()))
    }

    /// Runs with this task asleep, sends SIGTERM, and checks all stops.
    pub fn run_case(&self) -> Result<(), CaseError> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let pidfile = dir.path().join("slow.pid");
        let made = Command::new("mkfifo").arg(&pidfile).status()?;
        if !made.success() {
            return Err(CaseError::Wrong("mkfifo failed".into()));
        }
        SleepyWorkspace(self.0).write(&root, &pidfile)?;
        let shard = RunningShard::start_shard(&root)?;
        let slow = Self::start_alive(&pidfile)?;
        shard.terminate_shard()?;
        if slow.is_alive() {
            return Err(CaseError::Wrong("the slow task survived".into()));
        }
        Ok(())
    }
}
