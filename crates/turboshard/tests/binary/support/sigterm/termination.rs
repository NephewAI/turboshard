//! A shard stopped by SIGTERM.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::{AliveProcess, RunningShard, SleepyWorkspace, SlowTask};

/// How long the slow task may take to start before the test gives up.
const STARTING: Duration = Duration::from_secs(60);

/// A test case in which one task sleeps and then the shard receives SIGTERM.
pub struct TerminationCase(pub SlowTask);

impl TerminationCase {
    /// The slow task's process id, which is read from its pipe once the task
    /// writes it.
    fn start_alive(pidfile: &Path) -> eyre::Result<AliveProcess> {
        let (sent, text) = channel();
        let path: PathBuf = pidfile.to_path_buf();
        std::thread::spawn(move || sent.send(fs::read_to_string(path)).ok());
        let read = text
            .recv_timeout(STARTING)
            .map_err(|_| eyre::eyre!("no slow task started"))?;
        let pid = read?.trim().parse();
        pid.map(AliveProcess).map_err(|_| eyre::eyre!("pid"))
    }

    /// Runs the shard with this task asleep, sends SIGTERM, and checks that
    /// every process stops.
    pub fn run_case(&self) -> eyre::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let pidfile = dir.path().join("slow.pid");
        let made = Command::new("mkfifo").arg(&pidfile).status()?;
        if !made.success() {
            return Err(eyre::eyre!("mkfifo failed"));
        }
        SleepyWorkspace(self.0).write(&root, &pidfile)?;
        let shard = RunningShard::start_shard(&root)?;
        let slow = Self::start_alive(&pidfile)?;
        shard.terminate_shard()?;
        if slow.is_alive() {
            return Err(eyre::eyre!("the slow task survived"));
        }
        Ok(())
    }
}
