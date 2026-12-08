//! A shard stopped by SIGTERM.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::channel;
use std::time::Duration;

use super::{RunningShard, SleepyWorkspace};

/// How long the slow task may take to start before the test gives up.
const STARTING: Duration = Duration::from_secs(60);

/// A test case in which one task sleeps and then the shard receives SIGTERM.
pub struct TerminationCase {
    /// The number of the package whose script sleeps.
    pub package: u8,
    /// The name of the script that sleeps.
    pub script: &'static str,
}

/// Tells whether the process exists and is not a zombie.
fn is_alive(pid: u32) -> bool {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
    stat.is_ok_and(|stat| !stat.contains(") Z"))
}

impl TerminationCase {
    /// The slow task's process id, which is read from its pipe once the task
    /// writes it.
    fn read_slow_pid(pidfile: &Path) -> eyre::Result<u32> {
        let (sent, text) = channel();
        let path: PathBuf = pidfile.to_path_buf();
        std::thread::spawn(move || sent.send(fs::read_to_string(path)).ok());
        let read = text
            .recv_timeout(STARTING)
            .map_err(|_| eyre::eyre!("no slow task started"))?;
        Ok(read?.trim().parse()?)
    }

    /// Runs the shard with this task asleep, sends SIGTERM, and checks that
    /// every process stops.
    pub fn run_case(&self) -> eyre::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let pidfile = dir.path().join("slow.pid");
        let made = Command::new("mkfifo").arg(&pidfile).status()?;
        eyre::ensure!(made.success(), "mkfifo failed");
        SleepyWorkspace {
            package: self.package,
            script: self.script,
        }
        .write(&root, &pidfile)?;
        let shard = RunningShard::start_shard(&root)?;
        let slow = Self::read_slow_pid(&pidfile)?;
        shard.terminate_shard()?;
        eyre::ensure!(!is_alive(slow), "the slow task survived");
        Ok(())
    }
}
