//! A shard run by the real binary, stopped by the test.

use std::fs;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use assert_cmd::cargo::cargo_bin_cmd;

use super::CaseError;

/// How long a shard may outlive SIGTERM.
const LIMIT: Duration = Duration::from_secs(30);

/// What a GitHub step sets, so the binary starts as the action.
const STEP: [(&str, &str); 13] = [
    ("GITHUB_ACTIONS", "true"),
    ("GITHUB_REPOSITORY", "nephewai/turboshard"),
    ("GITHUB_API_URL", "https://api.github.com"),
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_RUN_ID", "45812345678"),
    ("GITHUB_RUN_ATTEMPT", "1"),
    (
        "GITHUB_WORKFLOW_REF",
        "o/r/.github/workflows/ci.yml@refs/heads/main",
    ),
    ("GITHUB_EVENT_NAME", "push"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/heads/main"),
    ("GITHUB_REF_NAME", "main"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
];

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
}

impl Running {
    /// Starts `turboshard run` on the workspace's tasks, as a GitHub step.
    pub fn start(root: &Path) -> Result<Self, CaseError> {
        let runner = root.with_file_name("runner");
        fs::create_dir_all(runner.join("temp"))?;
        fs::write(runner.join("event.json"), "{}")?;
        ["output", "summary", "env", "path", "state"]
            .into_iter()
            .try_for_each(|name| fs::write(runner.join(name), ""))?;
        let program = cargo_bin_cmd!("turboshard").get_program().to_owned();
        let child = Command::new(program)
            .envs(STEP)
            .env("GITHUB_EVENT_PATH", runner.join("event.json"))
            .env("GITHUB_OUTPUT", runner.join("output"))
            .env("GITHUB_STEP_SUMMARY", runner.join("summary"))
            .env("GITHUB_ENV", runner.join("env"))
            .env("GITHUB_PATH", runner.join("path"))
            .env("GITHUB_STATE", runner.join("state"))
            .env("RUNNER_TEMP", runner.join("temp"))
            .env("RUNNER_TOOL_CACHE", runner.join("tools"))
            .env("INPUT_COMMAND", "run")
            .env("INPUT_SHARD", serde_json::to_string(&entry())?)
            .env("GITHUB_WORKSPACE", root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        Ok(Self { child })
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
