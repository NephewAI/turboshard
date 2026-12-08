//! A shard run by the real binary, stopped by the test.

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use assert_cmd::cargo::cargo_bin_cmd;

use crate::helpers::binary_runner::{PLACED, github_variables};

/// How long a shard may outlive SIGTERM before the test fails.
const LIMIT: Duration = Duration::from_secs(30);

/// The shard's matrix entry, which lists the workspace's four tasks.
fn build_entry() -> serde_json::Value {
    let ids = ["p0#build", "p0#test", "p1#build", "p1#test"];
    let tasks = ids.map(
        |id| serde_json::json!({ "id": format!("slow-{id}"), "seconds": 1 }),
    );
    serde_json::json!({
        "name": "linux 1/1 · test", "group": "default", "index": 1,
        "pool": "linux", "runs-on": "ubuntu-latest", "cpus": 2, "ram": 8,
        "concurrency": 2, "workers": 1, "seconds": 4,
        "needs": {}, "has": {}, "tasks": tasks,
    })
}

/// A shard that runs as a child process of the test.
pub struct RunningShard {
    /// The child process that runs the shard.
    child: Child,
}

impl RunningShard {
    /// Starts `turboshard run` on the workspace's tasks, as a GitHub step
    /// would.
    pub fn start_shard(root: &Path) -> eyre::Result<Self> {
        let runner = root.with_file_name("runner");
        fs::create_dir_all(runner.join("temp"))?;
        fs::write(runner.join("event.json"), "{}")?;
        PLACED
            .iter()
            .filter(|(_, file)| !file.is_empty())
            .try_for_each(|(_, file)| fs::write(runner.join(file), ""))?;
        let program = cargo_bin_cmd!("turboshard").get_program().to_owned();
        let child = Command::new(program)
            .envs(github_variables(&runner))
            .env("GITHUB_EVENT_PATH", runner.join("event.json"))
            .env("RUNNER_TEMP", runner.join("temp"))
            .env("RUNNER_TOOL_CACHE", runner.join("tools"))
            .env("INPUT_COMMAND", "run")
            .env("INPUT_SHARD", serde_json::to_string(&build_entry())?)
            .env("GITHUB_WORKSPACE", root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self { child })
    }

    /// Sends SIGTERM, then waits for the child to exit within the time limit.
    pub fn terminate_shard(mut self) -> eyre::Result<()> {
        let pid =
            i32::try_from(self.child.id()).map_err(|_| eyre::eyre!("pid"))?;
        let pid = nix::unistd::Pid::from_raw(pid);
        nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGTERM)?;
        let (done, exited) = channel();
        std::thread::spawn(move || {
            done.send(self.child.wait()).ok();
        });
        let outlived = || eyre::eyre!("outlived SIGTERM by 30 s");
        exited
            .recv_timeout(LIMIT)
            .map(|_| ())
            .map_err(|_| outlived())
    }
}
