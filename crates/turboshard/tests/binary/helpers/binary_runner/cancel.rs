//! A shard run by the real binary and stopped by a signal at a chosen point.

use assert_cmd::cargo::cargo_bin_cmd;
use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use std::fs::{self, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use turboshard::StoredPlan;
use turboshard_plan::{
    MatrixEntry, PlanLocation, PlanStep, PlanStore, RoutedShard, RunAttempt,
    RunId, ShardList,
};
use turboshard_turbo::{CacheMock, RemoteCache, RunKey, TurboSettings};

use crate::helpers::binary_runner::{PLACED, github_variables};

#[path = "../../../../src/commands/commands_tests/helpers/git_commit.rs"]
mod git_commit;

use self::git_commit::init_and_commit;

/// How long a shard may outlive the signal before the test fails.
const LIMIT: Duration = Duration::from_secs(30);

/// The flag that makes opening a pipe for reading return at once.
const O_NONBLOCK: i32 = 0o4000;

/// How long the shard may take to reach the point where the test signals it.
const STARTING: Duration = Duration::from_secs(60);

/// The scripts of the four tasks, in the order `p0#build`, `p0#test`,
/// `p1#build` and `p1#test`, have these ids.
const TASK_IDS: [&str; 4] = ["p0#build", "p0#test", "p1#build", "p1#test"];

/// A script that records its process id in `{ran}` and in `{sync}`, then
/// sleeps in place of the shell.
pub const SLEEPS_AND_SYNCS: &str =
    "echo $$ >> {ran}; echo $$ > {sync}; exec sleep 600";

/// A script that records its process id in `{ran}` and sleeps.
pub const SLEEPS: &str = "echo $$ >> {ran}; exec sleep 600";

/// A script that writes its process id to `{sync}` and exits.
pub const SYNCS: &str = "echo $$ > {sync}";

/// A script that exits at once.
pub const PASSES: &str = "true";

/// A point in the shard's run that the test waits for before it signals.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    /// The run is being built, which is blocked in a file read.
    Build,
    /// A task has written its process id to the task pipe.
    Task,
    /// The setup has written its process id to the setup pipe.
    Setup,
}

/// A shard that a signal stops at a chosen point.
pub struct Cancellation {
    /// The signal that the test sends to the shard.
    pub signal: Signal,
    /// The scripts of the four tasks, where `{ran}` and `{sync}` stand for the
    /// paths of the files that a script writes its process id to.
    pub scripts: [&'static str; 4],
    /// Whether the second package's tasks wait for a setup that sleeps.
    pub gated: bool,
    /// The points that the test waits for before it signals.
    pub waits: &'static [Point],
    /// How many tasks of the shard start and leave their process id in the
    /// `{ran}` file.
    pub started: usize,
}

/// The files that the shard, its tasks and its setup share with the test.
struct Files {
    /// The pipe that a task writes its process id to.
    task: PathBuf,
    /// The pipe that the setup writes its process id to.
    setup: PathBuf,
    /// The file that each sleeping task appends its process id to.
    ran: PathBuf,
    /// The home directory, whose `.config/git/ignore` is a pipe.
    home: PathBuf,
    /// The process ids that the test read from the pipes.
    seen: Mutex<Vec<i32>>,
    /// The file that the shard's standard output goes to.
    stdout: PathBuf,
    /// The file that the shard's standard error goes to.
    stderr: PathBuf,
}

/// How many lines of each of the shard's streams a failure reports.
const TAIL_LINES: usize = 60;

impl Files {
    /// Makes the pipes and the configuration home under `dir`.
    fn make_files(dir: &Path, blocks_build: bool) -> eyre::Result<Self> {
        let files = Self {
            task: dir.join("task.pipe"),
            setup: dir.join("setup.pipe"),
            ran: dir.join("ran.log"),
            home: dir.join("home"),
            seen: Mutex::new(Vec::new()),
            stdout: dir.join("shard.out"),
            stderr: dir.join("shard.err"),
        };
        fs::create_dir_all(files.home.join(".config/git"))?;
        let ignore = files.home.join(".config/git/ignore");
        [
            Some(&files.task),
            Some(&files.setup),
            blocks_build.then_some(&ignore),
        ]
        .into_iter()
        .flatten()
        .try_for_each(|pipe| {
            let made = Command::new("mkfifo").arg(pipe).status()?;
            eyre::ensure!(made.success(), "mkfifo failed");
            Ok(())
        })?;
        Ok(files)
    }

    /// Reads, and remembers, the process id that the task and setup pipes
    /// hand over at each of the points.
    fn read_pids_at(&self, points: &[Point]) -> eyre::Result<()> {
        for (point, pipe) in
            [(Point::Task, &self.task), (Point::Setup, &self.setup)]
        {
            if points.contains(&point) {
                let pid = read_pipe(pipe)?.trim().parse()?;
                if let Ok(mut seen) = self.seen.lock() {
                    seen.push(pid);
                }
            }
        }
        Ok(())
    }

    /// Kills every process of the case that is still alive and returns each
    /// with its command line, given the text of the `ran` file.
    fn kill_survivors(&self, ran: &str) -> Vec<(i32, String)> {
        let seen = self.seen.lock().map(|seen| seen.clone());
        let alive: Vec<i32> = ran
            .lines()
            .filter_map(|line| line.trim().parse().ok())
            .chain(seen.unwrap_or_default())
            .filter(|pid| is_alive(*pid))
            .collect();
        let described = alive.iter().map(|pid| {
            let raw =
                fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            (*pid, String::from_utf8_lossy(&raw).replace('\0', " "))
        });
        let described: Vec<(i32, String)> = described.collect();
        for pid in &alive {
            kill(Pid::from_raw(*pid), Signal::SIGKILL).ok();
        }
        described
    }

    /// Adds the end of the shard's output to a failure message.
    fn explain_failure(&self, error: &eyre::Report) -> eyre::Report {
        let tail = |path: &Path| {
            let text = fs::read_to_string(path).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            let from = lines.len().saturating_sub(TAIL_LINES);
            lines.get(from..).unwrap_or_default().join("\n")
        };
        eyre::eyre!(
            "{error:#}\n--- shard stderr (last {TAIL_LINES} lines) ---\n{}\n\
             --- shard stdout ---\n{}",
            tail(&self.stderr),
            tail(&self.stdout)
        )
    }

    /// The steps of the setup that holds the second package's tasks back.
    fn hold_steps(&self) -> String {
        format!(
            "      - run: echo $$ > {}; exec sleep 600\n",
            self.setup.display()
        )
    }

    /// Fills the placeholders of a script.
    fn render_script(&self, script: &str) -> String {
        script
            .replace("{ran}", &self.ran.to_string_lossy())
            .replace("{sync}", &self.task.to_string_lossy())
    }
}

/// Gives a run id that no other shard of the process shares, so that each
/// shard finds its own plan in the shared mock cache.
fn next_run_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let counter = NEXT.fetch_add(1, Ordering::Relaxed);
    u64::from(std::process::id())
        .saturating_mul(1000)
        .saturating_add(counter)
}

/// Stores a plan that holds the entry in the mock cache under the run's
/// first attempt, as the plan job does.
fn store_plan(
    entry: &MatrixEntry,
    run_id: u64,
    team: &str,
    staging: &Path,
) -> eyre::Result<()> {
    let settings: TurboSettings = [
        ("TURBO_API", CacheMock::shared_instance().api_url()),
        ("TURBO_TEAMID", team.to_owned()),
        ("TURBO_TOKEN", "expected_token".to_owned()),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value))
    .collect();
    let key = RunKey {
        repository: String::from("nephewai/turboshard"),
        run: RunId(run_id),
        attempt: RunAttempt(1),
        step: build_plan_step(),
    };
    let plan = StoredPlan {
        shards: vec![entry.clone()],
        ..StoredPlan::default()
    };
    tokio::runtime::Runtime::new()?.block_on(async {
        let cache = RemoteCache::connect_remote_cache(
            &settings,
            staging.to_path_buf(),
        )?;
        cache.put_plan(&key, &plan).await?;
        Ok(cache.finish_uploads().await?)
    })
}

/// The step that stores the plans of these cases.
fn build_plan_step() -> PlanStep {
    PlanStep {
        job: String::from("plan"),
        action: String::from("__run"),
    }
}

/// A shard whose plan the mock cache holds.
struct StoredShard {
    /// The shard as the plan job's matrix names it.
    routed: RoutedShard,
    /// The variables that make the step find the run's plan.
    variables: Vec<(String, String)>,
}

impl StoredShard {
    /// Stores the plan of the shard that runs the four tasks, under a run of
    /// its own, and gives the shard with the variables that reach the plan.
    fn store_plan_of(gated: bool, staging: &Path) -> eyre::Result<Self> {
        let entry: MatrixEntry = serde_json::from_value(build_entry(gated))?;
        let run_id = next_run_id();
        let team = format!("team_run_{run_id}");
        store_plan(&entry, run_id, &team, staging)?;
        let group = entry.group.clone();
        let at = PlanLocation {
            attempt: RunAttempt(1),
            step: build_plan_step(),
            store: PlanStore::Turbo,
        };
        let routed = entry.route(group, ShardList::Shards, &at);
        let variables = [
            ("GITHUB_RUN_ID", run_id.to_string()),
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", team),
            ("TURBO_TOKEN", String::from("expected_token")),
        ];
        let variables = variables
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect();
        Ok(Self { routed, variables })
    }
}

/// The matrix entry of a shard that runs the four tasks.
fn build_entry(gated: bool) -> serde_json::Value {
    let tasks = TASK_IDS
        .map(|id| serde_json::json!({ "id": format!("slow-{id}"), "rank": 1 }));
    serde_json::json!({
        "name": "linux 1/1 · test", "group": "default", "index": 1,
        "pool": "linux", "runs-on": "ubuntu-latest", "cpus": 2, "ram": 8,
        "concurrency": 2, "workers": 1, "seconds": 4,
        "needs": { "hold": gated }, "has": {}, "tasks": tasks,
    })
}

/// Feeds the pipe that stands for a git ignore file, so that a read of it
/// blocks the build until the test lets go.
struct BlockedBuild {
    /// Says that the shard is reading the file and the build is blocked.
    reading: Receiver<()>,
    /// Lets the first read finish.
    release: Sender<()>,
    /// Ends the thread after the shard has exited.
    stop: Arc<AtomicBool>,
    /// The pipe.
    pipe: PathBuf,
}

impl BlockedBuild {
    /// Opens the pipe for writing, which blocks until the shard opens it for
    /// reading, then holds it open until released, and afterwards answers
    /// every read at once.
    fn start_blocking(pipe: PathBuf) -> Self {
        let (reading_tx, reading) = channel();
        let (release, release_rx) = channel::<()>();
        let stop = Arc::new(AtomicBool::new(false));
        let (feeder_pipe, feeder_stop) = (pipe.clone(), stop.clone());
        std::thread::spawn(move || {
            let held = OpenOptions::new().write(true).open(&feeder_pipe);
            reading_tx.send(()).ok();
            release_rx.recv().ok();
            drop(held);
            while !feeder_stop.load(Ordering::Acquire) {
                OpenOptions::new().write(true).open(&feeder_pipe).ok();
            }
        });
        Self {
            reading,
            release,
            stop,
            pipe,
        }
    }

    /// Ends the thread, which may be waiting for a reader that never comes.
    fn stop_feeding(&self) {
        self.stop.store(true, Ordering::Release);
        self.release.send(()).ok();
        OpenOptions::new()
            .read(true)
            .custom_flags(O_NONBLOCK)
            .open(&self.pipe)
            .ok();
    }
}

/// How the test starts the shard.
#[derive(Debug, Clone, Copy)]
enum Launch {
    /// The shard is the test's child.
    Direct,
    /// A shell that ignores SIGINT starts the shard, which inherits that.
    SigintIgnored,
}

impl Launch {
    /// Builds the command that starts `program` this way.
    fn make_command(self, program: std::ffi::OsString) -> Command {
        match self {
            Self::Direct => Command::new(program),
            Self::SigintIgnored => {
                let mut shell = Command::new("bash");
                shell.args(["-c", "trap '' INT; exec \"$0\""]).arg(program);
                shell
            }
        }
    }
}

/// A shard that runs as a child process of the test.
struct RunningShard {
    /// The shard's process id.
    pid: Pid,
    /// Delivers the shard's exit status.
    exited: Receiver<std::io::Result<ExitStatus>>,
}

impl RunningShard {
    /// Makes the files that the runner places beside the workspace.
    fn make_runner_files(root: &Path) -> eyre::Result<PathBuf> {
        let runner = root.with_file_name("runner");
        fs::create_dir_all(runner.join("temp"))?;
        fs::write(runner.join("event.json"), "{}")?;
        PLACED
            .iter()
            .filter(|(_, file)| !file.is_empty())
            .try_for_each(|(_, file)| fs::write(runner.join(file), ""))?;
        Ok(runner)
    }

    /// Starts `turboshard run` on the workspace's tasks, as a GitHub step
    /// would, started the way `launch` says.
    fn start(
        root: &Path,
        files: &Files,
        gated: bool,
        launch: Launch,
    ) -> eyre::Result<Self> {
        let runner = Self::make_runner_files(root)?;
        let stored = StoredShard::store_plan_of(gated, &runner.join("temp"))?;
        let program = cargo_bin_cmd!("turboshard").get_program().to_owned();
        let child: Child = launch
            .make_command(program)
            .envs(github_variables(&runner))
            .envs(stored.variables)
            .env("GITHUB_EVENT_PATH", runner.join("event.json"))
            .env("RUNNER_TEMP", runner.join("temp"))
            .env("RUNNER_TOOL_CACHE", runner.join("tools"))
            .env("HOME", &files.home)
            .env_remove("XDG_CONFIG_HOME")
            .env("TURBOSHARD_NODE", "node")
            .env("TURBOSHARD_ACTION_DIR", env!("TURBOSHARD_ACTION_DIR"))
            .env("INPUT_COMMAND", "run")
            .env("INPUT_SHARD", serde_json::to_string(&stored.routed)?)
            .env("GITHUB_WORKSPACE", root)
            .stdout(Stdio::from(fs::File::create(&files.stdout)?))
            .stderr(Stdio::from(fs::File::create(&files.stderr)?))
            .spawn()?;
        Self::watch_child(child)
    }

    /// Takes over the child, so that its exit status reaches the test.
    fn watch_child(child: Child) -> eyre::Result<Self> {
        let pid = Pid::from_raw(i32::try_from(child.id())?);
        let (done, exited) = channel();
        let waiting = Mutex::new(child);
        std::thread::spawn(move || {
            let waited = waiting.lock().map(|mut child| child.wait());
            if let Ok(status) = waited {
                done.send(status).ok();
            }
        });
        Ok(Self { pid, exited })
    }

    /// Waits for the shard to exit within the limit, and kills it otherwise.
    fn wait_for_exit(&self) -> eyre::Result<ExitStatus> {
        let waited = self.exited.recv_timeout(LIMIT);
        waited.map_or_else(
            |_| {
                kill(self.pid, Signal::SIGKILL).ok();
                Err(eyre::eyre!("the shard outlived the signal by 30 s"))
            },
            |status| Ok(status?),
        )
    }
}

/// Tells whether the process exists and is not a zombie.
fn is_alive(pid: i32) -> bool {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat"));
    stat.is_ok_and(|stat| !stat.contains(") Z"))
}

/// Reads what a process writes to the pipe, once it writes.
fn read_pipe(pipe: &Path) -> eyre::Result<String> {
    let (sent, text) = channel();
    let path = pipe.to_path_buf();
    std::thread::spawn(move || sent.send(fs::read_to_string(path)).ok());
    let read = text
        .recv_timeout(STARTING)
        .map_err(|_| eyre::eyre!("nothing wrote to {}", pipe.display()))?;
    Ok(read?)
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

impl Cancellation {
    /// Writes and commits the two-package workspace, whose scripts are this
    /// case's.
    fn write_workspace(
        &self,
        root: &Path,
        files: &Files,
        steps: &str,
    ) -> eyre::Result<()> {
        let config = format!(
            concat!(
                "tasks: [build, test]\n",
                "pools:\n  linux:\n    runs-on: ubuntu-latest\n",
                "    has: [linux]\n",
                "capabilities:\n  hold:\n    steps:\n{}",
            ),
            steps
        );
        fs::create_dir_all(root.join(".github"))?;
        [
            (".gitignore", ".turbo\nout\nnode_modules\n"),
            ("package.json", ROOT),
            (
                "pnpm-workspace.yaml",
                "packages:\n  - packages/*\nverifyDepsBeforeRun: false\n",
            ),
            ("pnpm-lock.yaml", LOCK),
            ("turbo.json", TURBO),
            (".github/turboshard.yml", &config),
        ]
        .iter()
        .try_for_each(|(name, text)| fs::write(root.join(name), text))?;
        (0..2u8)
            .try_for_each(|package| self.write_package(root, files, package))?;
        Ok(init_and_commit(root)?)
    }

    /// Writes one package with its manifest, its source file and, for a gated
    /// package, the tag that makes its tasks wait for the setup.
    fn write_package(
        &self,
        root: &Path,
        files: &Files,
        package: u8,
    ) -> eyre::Result<()> {
        let directory = root.join("packages").join(format!("p{package}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(directory.join("src/index.txt"), "x\n")?;
        let at = usize::from(package).saturating_mul(2);
        let script = |offset: usize| {
            self.scripts
                .get(at.saturating_add(offset))
                .map(|script| files.render_script(script))
        };
        let dependencies = if package == 1 {
            serde_json::json!({ "slow-p0": "workspace:*" })
        } else {
            serde_json::json!({})
        };
        let manifest = serde_json::json!({
            "name": format!("slow-p{package}"),
            "version": "1.0.0",
            "scripts": { "build": script(0), "test": script(1) },
            "dependencies": dependencies,
        });
        fs::write(directory.join("package.json"), manifest.to_string())?;
        (self.gated && package == 1)
            .then(|| {
                let tags = r#"{"extends":["//"],"tags":["needs:hold"]}"#;
                fs::write(directory.join("turbo.json"), tags)
            })
            .transpose()?;
        Ok(())
    }

    /// Runs the shard, signals it at the chosen point, and checks that it
    /// exits with status 1 and leaves no process behind.
    pub fn run_case(&self) -> eyre::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let blocks = self.waits.contains(&Point::Build);
        let files = Files::make_files(dir.path(), blocks)?;
        self.write_workspace(&root, &files, &files.hold_steps())?;
        let ignore = files.home.join(".config/git/ignore");
        let blocked = blocks.then(|| BlockedBuild::start_blocking(ignore));
        let launch = Launch::Direct;
        let shard = RunningShard::start(&root, &files, self.gated, launch)?;
        let outcome = self.signal_and_check(&shard, &files, blocked.as_ref());
        if let Some(blocked) = &blocked {
            blocked.stop_feeding();
        }
        let ran = fs::read_to_string(&files.ran).unwrap_or_default();
        let alive = files.kill_survivors(&ran);
        outcome
            .and_then(|()| {
                eyre::ensure!(
                    alive.is_empty(),
                    "processes survived: {alive:?}"
                );
                eyre::ensure!(
                    ran.lines().count() == self.started,
                    "tasks that started: {ran:?}"
                );
                Ok(())
            })
            .map_err(|error| files.explain_failure(&error))
    }

    /// Waits for the points that the case names, signals the shard and
    /// checks how it exits.
    fn signal_and_check(
        &self,
        shard: &RunningShard,
        files: &Files,
        blocked: Option<&BlockedBuild>,
    ) -> eyre::Result<()> {
        if let Some(blocked) = blocked {
            blocked
                .reading
                .recv_timeout(STARTING)
                .map_err(|_| eyre::eyre!("the build never read the file"))?;
        }
        files.read_pids_at(self.waits)?;
        kill(shard.pid, self.signal)?;
        if let Some(blocked) = blocked {
            blocked.release.send(()).ok();
        }
        let status = shard.wait_for_exit()?;
        eyre::ensure!(status.code() == Some(1), "exit status {status:?}");
        Ok(())
    }
}

/// A test case in which one task sleeps and then the shard receives SIGTERM.
pub struct TerminationCase {
    /// The number of the package whose script sleeps.
    pub package: u8,
    /// The name of the script that sleeps.
    pub script: &'static str,
}

impl TerminationCase {
    /// Runs the shard with this task asleep, sends SIGTERM, and checks that
    /// every process stops.
    pub fn run_case(&self) -> eyre::Result<()> {
        let id = format!("p{}#{}", self.package, self.script);
        let scripts = TASK_IDS
            .map(|task| if task == id { SLEEPS_AND_SYNCS } else { PASSES });
        Cancellation {
            signal: Signal::SIGTERM,
            scripts,
            gated: false,
            waits: &[Point::Task],
            started: 1,
        }
        .run_case()
    }
}

/// A shard started with SIGINT ignored, whose setup cancels a background step
/// that cleans up on SIGINT.
pub struct IgnoredInterrupt;

/// The setup's steps: a background step that traps SIGINT, a wait for it, and
/// its cancel.
const CANCELLED_STEPS: &str = concat!(
    "      - id: s\n        background: true\n        run: |\n",
    "          trap 'echo CLEANED > {dir}/cleaned; exit 0' INT\n",
    "          : > {dir}/up\n",
    "          while :; do sleep 0.05; done\n",
    "      - run: until [ -e {dir}/up ]; do sleep 0.05; done\n",
    "      - cancel: s\n",
);

impl IgnoredInterrupt {
    /// Runs the shard and checks that the cancelled step saw SIGINT, well
    /// before the grace period that ends in SIGTERM.
    pub fn run_case() -> eyre::Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().join("work");
        fs::create_dir_all(&root)?;
        let files = Files::make_files(dir.path(), false)?;
        let steps =
            CANCELLED_STEPS.replace("{dir}", &dir.path().to_string_lossy());
        Cancellation {
            signal: Signal::SIGINT,
            scripts: [PASSES; 4],
            gated: true,
            waits: &[],
            started: 0,
        }
        .write_workspace(&root, &files, &steps)?;
        let began = Instant::now();
        let launch = Launch::SigintIgnored;
        let shard = RunningShard::start(&root, &files, true, launch)?;
        let outcome = shard
            .wait_for_exit()
            .and_then(|status| Self::check_cleanup(status, dir.path(), began));
        outcome.map_err(|error| files.explain_failure(&error))
    }

    /// Checks that the shard succeeded, that the step cleaned up in `dir` and
    /// that all of it took less than the SIGTERM grace after `began`.
    fn check_cleanup(
        status: ExitStatus,
        dir: &Path,
        began: Instant,
    ) -> eyre::Result<()> {
        eyre::ensure!(status.success(), "exit status {status:?}");
        eyre::ensure!(
            dir.join("cleaned").exists(),
            "the step never saw SIGINT"
        );
        eyre::ensure!(
            began.elapsed() < Duration::from_secs(7),
            "the cancel waited for the SIGTERM grace"
        );
        Ok(())
    }
}
