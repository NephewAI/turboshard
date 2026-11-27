//! A shard stopped by SIGTERM.

use std::fs;

use super::{Alive, CaseError, Running, SleepyWorkspace, Slow};

/// The line the slow script prints once it runs.
const STARTED: &str = "SLOWSTARTED";

/// A case: one task asleep, then SIGTERM.
pub struct Termination(pub Slow);

impl Termination {
    /// The slow task's pid, from its file.
    fn pid(text: &str) -> Result<Alive, CaseError> {
        let pid = text.trim().parse();
        pid.map(Alive).map_err(|_| CaseError::Wrong("pid".into()))
    }

    /// Runs with this task asleep, sends SIGTERM, and checks all stops.
    pub fn run(&self) -> Result<(), CaseError> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let pidfile = dir.path().join("slow.pid");
        SleepyWorkspace(self.0).write(&root, &pidfile)?;
        let shard = Running::start(&root)?;
        shard.wait_for(STARTED)?;
        let slow = Self::pid(&fs::read_to_string(&pidfile)?)?;
        shard.terminate()?;
        if slow.is() {
            return Err(CaseError::Wrong("the slow task survived".into()));
        }
        Ok(())
    }
}
