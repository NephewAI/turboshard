//! A shard run by the real binary, stopped by SIGTERM.

use assert_cmd::cargo::cargo_bin_cmd;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::channel;
use std::time::Duration;

use crate::helpers::binary_runner::{PLACED, github_variables};

#[path = "../../../../src/commands/commands_tests/helpers/git_commit.rs"]
mod git_commit;

use self::git_commit::init_and_commit;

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

/// The text of the root `package.json`.
const ROOT: &str = concat!(
    r#"{"name":"root","private":true,"#,
    r#""devDependencies":{"turbo":"2.11.13"},"#,
    r#""devEngines":{"packageManager":{"name":"pnpm","#,
    r#""version":"^9.0.0","onFail":"ignore"}}}"#,
);

/// The text of the pnpm lockfile.
const LOCK: &str = concat!(
    "lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n\n",
    "  packages/p0: {}\n\n  packages/p1: {}\n",
);

/// The text of `turbo.json`.
const TURBO: &str = concat!(
    r#"{"tasks":{"build":{"dependsOn":["^build"]},"#,
    r#""test":{"dependsOn":["build"]}}}"#,
);

/// The text of the turboshard config file.
const CONFIG: &str = concat!(
    "tasks: [build, test]\n",
    "pools:\n  linux:\n    runs-on: ubuntu-latest\n    has: [linux]\n",
);

/// The files at the workspace root, by path relative to it.
const ROOT_FILES: [(&str, &str); 6] = [
    (".gitignore", ".turbo\nout\nnode_modules\n"),
    ("package.json", ROOT),
    (
        "pnpm-workspace.yaml",
        "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
    ),
    ("pnpm-lock.yaml", LOCK),
    ("turbo.json", TURBO),
    (".github/turboshard.yml", CONFIG),
];

/// The two-package workspace, with one script asleep.
pub struct SleepyWorkspace {
    /// The number of the package whose script sleeps.
    pub package: u8,
    /// The name of the script that sleeps.
    pub script: &'static str,
}

impl SleepyWorkspace {
    /// Writes and commits the workspace, where the slow script records its
    /// process id.
    pub fn write(&self, root: &Path, pidfile: &Path) -> eyre::Result<()> {
        fs::create_dir_all(root.join(".github"))?;
        ROOT_FILES
            .iter()
            .try_for_each(|(name, text)| fs::write(root.join(name), text))?;
        (0..2u8).try_for_each(|package| {
            self.write_package(root, package, pidfile)
        })?;
        Ok(init_and_commit(root)?)
    }

    /// Returns the script of a package, which sleeps for the slow package and
    /// then writes its process id.
    fn build_script(&self, package: u8, name: &str, pidfile: &Path) -> String {
        if (self.package, self.script) == (package, name) {
            let pid = pidfile.display();
            format!("echo $$ > {pid}; exec sleep 600")
        } else {
            "true".to_owned()
        }
    }

    /// Writes one package with its manifest and a source file.
    fn write_package(
        &self,
        root: &Path,
        package: u8,
        pidfile: &Path,
    ) -> eyre::Result<()> {
        let directory = root.join("packages").join(format!("p{package}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), "x\n")?;
        let dependencies = if package == 1 {
            serde_json::json!({ "slow-p0": "workspace:*" })
        } else {
            serde_json::json!({})
        };
        let build = self.build_script(package, "build", pidfile);
        let test = self.build_script(package, "test", pidfile);
        let manifest = serde_json::json!({
            "name": format!("slow-p{package}"),
            "version": "1.0.0",
            "scripts": { "build": build, "test": test },
            "dependencies": dependencies,
        });
        Ok(fs::write(
            directory.join("package.json"),
            manifest.to_string(),
        )?)
    }
}
