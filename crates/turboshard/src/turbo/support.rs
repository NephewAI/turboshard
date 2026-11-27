//! Generated pnpm workspaces, turbo's cache mock, and shards run in separate clones.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use bolero_generator::{TypeGenerator, produce};
use indexmap::IndexMap;
use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{
    Concurrency, Cpus, JobGroup, MatrixEntry, MatrixTask, PackageName,
    PoolName, Ram, Rendered, RenderedRunsOn, Seconds, ShardIndex, ShardName,
    TaskKey, Workers,
};

use crate::environment::{VarName, VarValue};
use crate::turbo::graph::{
    Graph, LoadOptions, Loaded, PackageManagerCheck, RequestedTask, Walk,
};
use crate::turbo::settings::TurboSettings;

mod cases;

/// What fails a case before its assertions run.
#[derive(Debug, thiserror::Error)]
pub(super) enum Failure {
    /// The disk refused.
    #[error(transparent)]
    Io(#[from] std::io::Error),
    /// A path was not absolute.
    #[error(transparent)]
    Path(#[from] turbopath::PathError),
    /// Turbo's graph failed.
    #[error(transparent)]
    Graph(#[from] crate::turbo::graph::GraphError),
    /// A shard failed to run.
    #[error(transparent)]
    Shard(#[from] crate::turbo::shard::ShardError),
    /// The cache failed.
    #[error(transparent)]
    Cache(#[from] crate::turbo::cache::CacheError),
    /// A command exited unsuccessfully.
    #[error("`{0}` failed")]
    Command(String),
}

/// How a package's script ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Script {
    /// Succeeds.
    Pass,
    /// Prints a failure line and exits 1.
    Fail,
    /// The package defines no such script.
    Missing,
}

/// One package of a workspace.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FixturePackage {
    /// Bit `n` depends on package `n`, when that comes earlier.
    #[generator(0..8u8)]
    links: u8,
    /// The `build` script.
    build: Script,
    /// The `test` script.
    test: Script,
}

/// Where an edit lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Place {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file no task lists as an input.
    Outside,
}

/// An edit to one package's files.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) struct Edit {
    /// Which package, modulo the package count.
    package: u8,
    /// Where in it.
    place: Place,
}

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FixtureWorkspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    packages: Vec<FixturePackage>,
}

/// A workspace written to disk and committed.
pub(super) struct Written {
    /// The temp directory.
    pub(super) dir: tempfile::TempDir,
    /// This case's number, in every package name.
    pub(super) case: usize,
}

/// How many workspaces this process wrote.
static CASES: AtomicUsize = AtomicUsize::new(0);

/// The port of the process's one cache mock.
static MOCK_PORT: LazyLock<u16> = LazyLock::new(start_mock);

/// Starts the mock on its own thread and runtime, and waits until it listens.
fn start_mock() -> u16 {
    let port = turborepo_vercel_api_mock::request_open_port().unwrap_or(0);
    let (ready, listening) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Runtime::new() else {
            return;
        };
        let (up, up_rx) = tokio::sync::oneshot::channel();
        runtime.spawn(turborepo_vercel_api_mock::start_test_server(
            port,
            Some(up),
        ));
        runtime.block_on(async {
            up_rx.await.ok();
            ready.send(()).ok();
            std::future::pending::<()>().await;
        });
    });
    listening.recv().ok();
    port
}

impl Script {
    /// The package.json script text, when the package has one.
    fn text(self, name: &str) -> Option<String> {
        match self {
            Self::Pass => {
                Some(format!("mkdir -p out && echo {name} > out/{name}.txt"))
            }
            Self::Fail => Some("echo FAIL boom; exit 1".to_owned()),
            Self::Missing => None,
        }
    }
}

impl FixtureWorkspace {
    /// The package names, from the case.
    fn names(&self, case: usize) -> Vec<String> {
        (0..self.packages.len())
            .map(|n| format!("c{case}-p{n}"))
            .collect()
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(super) fn write(&self) -> Result<Written, Failure> {
        let case = CASES.fetch_add(1, Ordering::Relaxed);
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        let names = self.names(case);
        fs::write(root.join(".gitignore"), ".turbo\nout\nnode_modules\n")?;
        fs::write(
            root.join("package.json"),
            r#"{"name":"root","private":true,"devDependencies":{"turbo":"2.11.13"},"devEngines":{"packageManager":{"name":"pnpm","version":"^9.0.0","onFail":"ignore"}}}"#,
        )?;
        fs::write(
            root.join("pnpm-workspace.yaml"),
            "packages:\n  - packages/*\n",
        )?;
        fs::write(root.join("pnpm-lock.yaml"), Self::lockfile(&names))?;
        fs::write(root.join("turbo.json"), TURBO_JSON)?;
        for (n, package) in self.packages.iter().enumerate() {
            package.write(root, n, &names)?;
        }
        Git::run(root, &["init", "-q", "-b", "main"])?;
        Git::commit(root)?;
        Ok(Written { dir, case })
    }

    /// A pnpm lockfile with no external dependencies.
    fn lockfile(names: &[String]) -> String {
        let mut text =
            String::from("lockfileVersion: '9.0'\n\nimporters:\n\n  .: {}\n");
        for (n, _) in names.iter().enumerate() {
            write!(text, "\n  packages/p{n}: {{}}\n").ok();
        }
        text
    }

    /// The tasks that fail when run: failing scripts whose prerequisites all pass.
    pub(super) fn expected_failures(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.names(case);
        let mut built: Vec<bool> = Vec::new();
        let mut failed = BTreeSet::new();
        for (n, package) in self.packages.iter().enumerate() {
            let name = names.get(n).cloned().unwrap_or_default();
            let deps_ok = package
                .deps(n)
                .iter()
                .all(|dep| built.get(*dep).copied().unwrap_or(true));
            let build_ok = deps_ok && package.build != Script::Fail;
            if deps_ok && package.build == Script::Fail {
                failed.insert(key(&name, "build"));
            }
            if build_ok && package.test == Script::Fail {
                failed.insert(key(&name, "test"));
            }
            built.push(build_ok);
        }
        failed
    }

    /// Every task a package defines, by id.
    pub(super) fn tasks(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.names(case);
        let mut tasks = BTreeSet::new();
        for (package, name) in self.packages.iter().zip(&names) {
            if package.build != Script::Missing {
                tasks.insert(key(name, "build"));
            }
            if package.test != Script::Missing {
                tasks.insert(key(name, "test"));
            }
        }
        tasks
    }
}

/// The turbo.json every workspace shares.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "build": { "dependsOn": ["^build"], "inputs": ["src/**", "package.json"], "outputs": ["out/**"] },
    "test": { "dependsOn": ["build"], "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// A task id from its parts.
fn key(package: &str, task: &str) -> TaskKey {
    TaskKey {
        package: package.into(),
        task: task.into(),
    }
}

impl FixturePackage {
    /// The earlier packages this one depends on.
    fn deps(&self, at: usize) -> Vec<usize> {
        [1u8, 2, 4]
            .iter()
            .take(at)
            .enumerate()
            .filter(|(_, bit)| self.links & **bit != 0)
            .map(|(n, _)| n)
            .collect()
    }

    /// Writes the package's manifest and one source file.
    fn write(
        &self,
        root: &Path,
        at: usize,
        names: &[String],
    ) -> Result<(), Failure> {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src"))?;
        fs::write(
            directory.join("src").join("index.txt"),
            format!("package {at}\n"),
        )?;
        fs::write(directory.join("NOTES.md"), "notes\n")?;
        let mut scripts = Vec::new();
        for (name, script) in [("build", self.build), ("test", self.test)] {
            if let Some(text) = script.text(name) {
                scripts.push(format!("\"{name}\": \"{text}\""));
            }
        }
        let deps: Vec<String> = self
            .deps(at)
            .into_iter()
            .filter_map(|dep| names.get(dep))
            .map(|name| format!("\"{name}\": \"workspace:*\""))
            .collect();
        let name = names.get(at).cloned().unwrap_or_default();
        let manifest = format!(
            "{{\"name\":\"{name}\",\"version\":\"1.0.0\",\"scripts\":{{{}}},\"dependencies\":{{{}}}}}\n",
            scripts.join(","),
            deps.join(","),
        );
        fs::write(directory.join("package.json"), manifest)?;
        Ok(())
    }
}

/// Runs git in a directory.
pub(super) struct Git;

impl Git {
    /// Runs `git` with `args` in `dir`.
    pub(super) fn run(dir: &Path, args: &[&str]) -> Result<(), Failure> {
        let status =
            Command::new("git").arg("-C").arg(dir).args(args).status()?;
        if status.success() {
            Ok(())
        } else {
            Err(Failure::Command(format!("git {}", args.join(" "))))
        }
    }

    /// Stages and commits everything.
    pub(super) fn commit(dir: &Path) -> Result<(), Failure> {
        Self::run(dir, &["add", "-A"])?;
        Self::run(
            dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                "case",
            ],
        )
    }

    /// Clones `from` into a new temp dir.
    pub(super) fn clone_of(from: &Path) -> Result<tempfile::TempDir, Failure> {
        let dir = tempfile::tempdir()?;
        let target = dir.path().join("clone");
        let status = Command::new("git")
            .arg("clone")
            .arg("-q")
            .arg(from)
            .arg(&target)
            .status()?;
        if !status.success() {
            return Err(Failure::Command("git clone".to_owned()));
        }
        Ok(dir)
    }
}

impl Written {
    /// The repository root.
    pub(super) fn root(&self) -> PathBuf {
        self.dir.path().to_path_buf()
    }

    /// The root as turbo takes it.
    pub(super) fn turbo_root(&self) -> Result<AbsoluteSystemPathBuf, Failure> {
        Ok(AbsoluteSystemPathBuf::try_from(self.dir.path())?)
    }

    /// Turbo's settings for this case: the shared mock, and the case's own team.
    pub(super) fn settings(&self) -> TurboSettings {
        let vars = [
            ("TURBO_API", format!("http://127.0.0.1:{}", *MOCK_PORT)),
            ("TURBO_TEAMID", format!("team_case_{}", self.case)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        TurboSettings::from_pairs(
            vars.into_iter().map(|(name, value)| {
                (VarName::from(name), VarValue::from(value))
            }),
        )
    }

    /// Options that list `build` and `test` of every package.
    pub(super) fn options(&self, walk: Walk) -> LoadOptions {
        LoadOptions {
            tasks: vec![
                RequestedTask::from("build"),
                RequestedTask::from("test"),
            ],
            walk,
            affected_base: None,
            settings: self.settings(),
            package_manager: PackageManagerCheck::Required,
        }
    }

    /// Loads turbo's graph at `root` with `walk`.
    pub(super) async fn load(
        &self,
        root: &Path,
        walk: Walk,
    ) -> Result<Loaded, Failure> {
        let root = AbsoluteSystemPathBuf::try_from(root)?;
        Ok(Graph::load(root, self.options(walk)).await?)
    }

    /// Applies an edit to the files under `root`, without committing it.
    pub(super) fn edit_in(
        root: &Path,
        edit: Edit,
        packages: usize,
    ) -> Result<(), Failure> {
        let at = edit.package(packages);
        let package = root.join("packages").join(format!("p{at}"));
        let file = match edit.place {
            Place::Input => package.join("src").join("index.txt"),
            Place::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file)?;
        text.push_str("edited\n");
        fs::write(file, text)?;
        Ok(())
    }
}

/// Entries for a graph, one per package, each listing that package's tasks with their hashes.
pub(super) struct Entries;

impl Entries {
    /// A shard entry for `tasks`, hashed as `graph` hashes them.
    pub(super) fn entry(
        graph: &Graph,
        tasks: &[TaskKey],
        index: u16,
    ) -> MatrixEntry {
        let tasks: IndexMap<TaskKey, MatrixTask> = tasks
            .iter()
            .map(|key| {
                let hash =
                    graph.tasks.get(key).and_then(|task| task.hash.clone());
                let task = MatrixTask {
                    seconds: Seconds(1),
                    hash,
                    env: BTreeMap::new(),
                };
                (key.clone(), task)
            })
            .collect();
        MatrixEntry {
            name: ShardName::from(format!("linux {index}/9 · test")),
            group: JobGroup::from("default"),
            index: ShardIndex(index),
            pool: PoolName::from("test"),
            runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
            cpus: Cpus(2),
            ram: Ram(8),
            concurrency: Concurrency(2),
            workers: Workers(1),
            seconds: Seconds(1),
            needs: BTreeMap::new(),
            has: BTreeMap::new(),
            env: BTreeMap::new(),
            tasks,
        }
    }

    /// One entry per package: that package's tasks, among `all`.
    pub(super) fn per_package(
        graph: &Graph,
        all: &BTreeSet<TaskKey>,
    ) -> Vec<MatrixEntry> {
        let mut by_package: BTreeMap<PackageName, Vec<TaskKey>> =
            BTreeMap::new();
        for task in all {
            by_package
                .entry(task.package.clone())
                .or_default()
                .push(task.clone());
        }
        by_package
            .values()
            .zip(1u16..)
            .map(|(tasks, index)| Self::entry(graph, tasks, index))
            .collect()
    }
}

/// A shard with no setups: every capability is ready at once.
pub(super) struct NoSetups;

impl crate::readiness::Readiness for NoSetups {
    fn wait(
        &self,
        _needs: &BTreeSet<turboshard_plan::CapName>,
    ) -> crate::readiness::Waiting {
        Box::pin(async { Ok(crate::readiness::Exports::default()) })
    }
}

/// Runs async cases from a bolero property on a multi-thread test.
pub(super) struct Block;

impl Block {
    /// Drives `case` to completion from the property's sync closure.
    pub(super) fn on<Case: Future>(case: Case) -> Case::Output {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(case)
        })
    }
}

impl FixtureWorkspace {
    /// The same workspace with every failing script passing.
    pub(super) fn passing(&self) -> Self {
        let pass = |script: Script| {
            if script == Script::Fail {
                Script::Pass
            } else {
                script
            }
        };
        Self {
            packages: self
                .packages
                .iter()
                .map(|package| FixturePackage {
                    links: package.links,
                    build: pass(package.build),
                    test: pass(package.test),
                })
                .collect(),
        }
    }

    /// How many packages there are.
    pub(super) fn count(&self) -> usize {
        self.packages.len()
    }

    /// Whether package `at` defines a task.
    pub(super) fn defines_tasks(&self, at: usize) -> bool {
        self.packages.get(at).is_some_and(|package| {
            package.build != Script::Missing || package.test != Script::Missing
        })
    }
}

impl Edit {
    /// The package the edit lands in, among `count`.
    pub(super) fn package(self, count: usize) -> usize {
        usize::from(self.package).checked_rem(count).unwrap_or(0)
    }

    /// Where the edit lands.
    pub(super) const fn place(self) -> Place {
        self.place
    }
}

impl Git {
    /// A clone's root as turbo takes it.
    pub(super) fn clone_root(
        clone: &tempfile::TempDir,
    ) -> Result<AbsoluteSystemPathBuf, Failure> {
        Ok(AbsoluteSystemPathBuf::try_from(
            clone.path().join("clone").as_path(),
        )?)
    }
}

impl Written {
    /// The options every shard of the case runs with.
    pub(super) fn shard_options(&self) -> crate::turbo::shard::ShardOptions {
        crate::turbo::shard::ShardOptions {
            settings: self.settings(),
            ..crate::turbo::shard::ShardOptions::default()
        }
    }
}

impl Written {
    /// An empty directory and a case number, for properties that need only the cache mock.
    pub(super) fn mock_only() -> Result<Self, Failure> {
        Ok(Self {
            dir: tempfile::tempdir()?,
            case: CASES.fetch_add(1, Ordering::Relaxed),
        })
    }
}

impl Git {
    /// An empty temp dir.
    pub(super) fn scratch() -> Result<tempfile::TempDir, Failure> {
        Ok(tempfile::tempdir()?)
    }
}

impl Entries {
    /// An entry that lists each task with its planned seconds and no hash.
    pub(super) fn timed(tasks: &[(TaskKey, u32)]) -> MatrixEntry {
        let mut entry = Self::entry(&Graph::default(), &[], 1);
        entry.tasks = tasks
            .iter()
            .map(|(key, seconds)| {
                let task = MatrixTask {
                    seconds: Seconds(*seconds),
                    hash: None,
                    env: BTreeMap::new(),
                };
                (key.clone(), task)
            })
            .collect();
        entry
    }
}

/// Which task of the two-package workspace sleeps until it is stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum Slow {
    /// `p0#build`.
    FirstBuild,
    /// `p0#test`.
    FirstTest,
    /// `p1#build`.
    SecondBuild,
    /// `p1#test`.
    SecondTest,
}

impl Slow {
    /// The package number and script name.
    fn at(self) -> (usize, &'static str) {
        match self {
            Self::FirstBuild => (0, "build"),
            Self::FirstTest => (0, "test"),
            Self::SecondBuild => (1, "build"),
            Self::SecondTest => (1, "test"),
        }
    }
}

impl FixtureWorkspace {
    /// Two passing packages, the second depending on the first.
    pub(super) fn pair() -> Self {
        let package = |links| FixturePackage {
            links,
            build: Script::Pass,
            test: Script::Pass,
        };
        Self {
            packages: vec![package(0), package(1)],
        }
    }
}

/// The line the slow script prints once it runs.
pub(super) const STARTED: &str = "SLOWSTARTED";

impl Written {
    /// Makes one script sleep, after writing its process id to `pidfile`, and commits.
    pub(super) fn make_slow(
        &self,
        slow: Slow,
        pidfile: &Path,
    ) -> Result<(), Failure> {
        let (at, name) = slow.at();
        let manifest = self
            .dir
            .path()
            .join("packages")
            .join(format!("p{at}"))
            .join("package.json");
        let text = fs::read_to_string(&manifest)?;
        let pass = Script::Pass.text(name).unwrap_or_default();
        let sleepy = format!(
            "echo $$ > {}; echo SLOW'STARTED'; exec sleep 600",
            pidfile.display()
        );
        fs::write(&manifest, text.replace(&pass, &sleepy))?;
        Git::commit(self.dir.path())
    }

    /// The task ids of the pair, for the runner's arguments.
    pub(super) fn pair_tasks(&self) -> Vec<String> {
        (0..2)
            .flat_map(|at| {
                ["build", "test"]
                    .map(|task| format!("c{}-p{at}#{task}", self.case))
            })
            .collect()
    }
}

/// Whether a process still runs; a zombie counts as gone.
pub(super) struct Alive;

impl Alive {
    /// Whether process `pid` exists and is not a zombie.
    pub(super) fn is(pid: u32) -> bool {
        fs::read_to_string(format!("/proc/{pid}/stat"))
            .is_ok_and(|stat| !stat.contains(") Z"))
    }
}

/// The example binary that runs a shard, built beside the tests.
pub(super) struct Runner;

impl Runner {
    /// Where cargo put the `shard_runner` example, next to the test binary's `deps`.
    pub(super) fn path() -> Result<PathBuf, Failure> {
        let test = std::env::current_exe()?;
        let debug = test.parent().and_then(Path::parent);
        let path = debug.map(|dir| dir.join("examples").join("shard_runner"));
        path.filter(|path| path.exists()).ok_or_else(|| {
            Failure::Command("shard_runner example isn't built".to_owned())
        })
    }
}

impl Alive {
    /// Sends SIGTERM to process `pid`.
    pub(super) fn terminate(pid: u32) -> Result<(), Failure> {
        let pid = i32::try_from(pid)
            .map_err(|_| Failure::Command("pid".to_owned()))?;
        nix::sys::signal::kill(
            nix::unistd::Pid::from_raw(pid),
            nix::sys::signal::Signal::SIGTERM,
        )
        .map_err(|error| Failure::Command(error.to_string()))
    }
}

impl FixtureWorkspace {
    /// Whether an edit to package `at`'s sources reaches a task that runs: its own, or a dependent's.
    pub(super) fn reaches_a_task(&self, at: usize) -> bool {
        let mut reached = vec![at];
        let mut next = 0;
        while let Some(package) = reached.get(next).copied() {
            next = next.saturating_add(1);
            for (dependent, candidate) in self.packages.iter().enumerate() {
                if candidate.deps(dependent).contains(&package)
                    && !reached.contains(&dependent)
                {
                    reached.push(dependent);
                }
            }
        }
        reached
            .into_iter()
            .any(|package| self.defines_tasks(package))
    }
}

/// How many generated cases a heavy property runs; the rest return at once.
pub(super) struct Budget(AtomicUsize);

impl Budget {
    /// A budget of `cases`.
    pub(super) const fn of(cases: usize) -> Self {
        Self(AtomicUsize::new(cases))
    }

    /// Whether a case may run, spending one.
    pub(super) fn spend(&self) -> bool {
        self.0
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            })
            .is_ok()
    }
}

/// A shard running as a child process, whose output is read line by line.
struct Running {
    /// The child.
    child: std::process::Child,
    /// Its stdout lines.
    lines: std::sync::mpsc::Receiver<String>,
}

impl Running {
    /// Starts the runner example on the pair's tasks in `clone`.
    fn start(
        written: &Written,
        clone: &tempfile::TempDir,
    ) -> Result<Self, Failure> {
        let mut child = Command::new(Runner::path()?)
            .arg(clone.path().join("clone"))
            .args(written.pair_tasks())
            .stdout(std::process::Stdio::piped())
            .spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or(Failure::Command("stdout".into()))?;
        let (lines_tx, lines) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead;
            let read = std::io::BufReader::new(stdout)
                .lines()
                .map_while(Result::ok);
            for line in read {
                if lines_tx.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, lines })
    }

    /// Waits up to two minutes for an output line holding `marker`.
    fn wait_for(&self, marker: &str) -> Result<(), Failure> {
        let limit = std::time::Duration::from_secs(120);
        loop {
            let line = self.lines.recv_timeout(limit);
            let line = line
                .map_err(|_| Failure::Command("no slow task started".into()))?;
            if line.contains(marker) {
                return Ok(());
            }
        }
    }

    /// Sends SIGTERM and waits up to 30 seconds for the child to exit.
    fn terminate_within_30_seconds(mut self) -> Result<(), Failure> {
        Alive::terminate(self.child.id())?;
        let (done_tx, done) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            done_tx.send(self.child.wait()).ok();
        });
        let limit = std::time::Duration::from_secs(30);
        done.recv_timeout(limit).map(|_| ()).map_err(|_| {
            Failure::Command("the shard outlived SIGTERM by 30 s".into())
        })
    }
}

impl Slow {
    /// Runs the pair as a shard with this task asleep, sends SIGTERM, and checks it all stops.
    pub(super) fn terminate_shard(self) -> Result<(), Failure> {
        let written = FixtureWorkspace::pair().write()?;
        let name = format!("slow-{}.pid", written.case);
        let pidfile = written.root().join("..").join(name);
        written.make_slow(self, &pidfile)?;
        let clone = Git::clone_of(&written.root())?;
        let shard = Running::start(&written, &clone)?;
        shard.wait_for(STARTED)?;
        let text = fs::read_to_string(&pidfile)?;
        let pid: u32 = text
            .trim()
            .parse()
            .map_err(|_| Failure::Command("pid".into()))?;
        shard.terminate_within_30_seconds()?;
        if Alive::is(pid) {
            return Err(Failure::Command("the slow task survived".into()));
        }
        Ok(())
    }
}

impl Entries {
    /// The hashes of the tasks that have a script, which are the ones that run.
    pub(super) fn scripted(graph: &Graph) -> Vec<turboshard_plan::TaskHash> {
        let scripted = graph
            .tasks
            .values()
            .filter(|task| task.script == turboshard_plan::Script::Present);
        scripted.filter_map(|task| task.hash.clone()).collect()
    }
}
