//! A task's command running with the preload shim, and the logs it leaves.

use std::ffi::OsStr;
use std::io;
use std::path::Path;
use std::time::SystemTime;

use tempfile::TempDir;
use turborepo_process::Command;

use super::access::AccessLog;
use super::paths::PathClassifier;
use super::shim_replay::ShimReplay;

/// The variable that makes the preload shim load into a process.
const PRELOAD_VARIABLE: &str = "LD_PRELOAD";
/// The variable that tells the shim where to write its logs.
const LOG_DIRECTORY_VARIABLE: &str = "TURBOSHARD_TRACE_DIR";
/// The variable that names the program which runs the task's script, so that
/// the shim tells its own reads of package manifests from the script's.
const RUNNER_VARIABLE: &str = "TURBOSHARD_TRACE_RUNNER";
/// The one script runner known to use no dependency list of the root manifest.
const KNOWN_RUNNER: &str = "pnpm";

/// # Watched Task
///
/// A task whose command runs with the shim. Its log directory goes away with
/// it.
pub(super) struct WatchedTask {
    /// The directory that the shim's logs go to.
    logs: TempDir,
    /// When the command was handed to the process manager.
    started: SystemTime,
}

impl WatchedTask {
    /// Makes `command` load the library at `shim` and write its logs into a
    /// new directory under `scratch`.
    pub(super) fn start_watching(
        scratch: &Path,
        shim: &Path,
        command: &mut Command,
    ) -> io::Result<Self> {
        let logs = tempfile::Builder::new()
            .prefix("trace-")
            .tempdir_in(scratch)?;
        let program = Path::new(command.program()).file_name();
        if program == Some(OsStr::new(KNOWN_RUNNER)) {
            command.env(RUNNER_VARIABLE, KNOWN_RUNNER);
        }
        command
            .env(PRELOAD_VARIABLE, shim)
            .env(LOG_DIRECTORY_VARIABLE, logs.path());
        Ok(Self {
            logs,
            started: SystemTime::now(),
        })
    }

    /// Reads what the task's processes logged into an access log.
    pub(super) fn replay_logs(&self, classifier: &PathClassifier) -> AccessLog {
        ShimReplay {
            classifier,
            started: self.started,
        }
        .replay_logs(self.logs.path())
    }
}
