//! A repository on disk and a recorder, for running real processes under the
//! watch.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::{Arc, Mutex};

use tempfile::TempDir;
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};
use turbopath::AbsoluteSystemPathBuf;
use turborepo_process::Command;
use turboshard_plan::{RunAttempt, RunId, ShardName, ShortHash, TaskKey};

use crate::trace::RecordedTrace;
use crate::trace::ShardTracing;
use crate::trace::TaskBasis;
use crate::trace::TestShim;
use crate::trace::TraceSettings;
use crate::trace::recorder::TraceRecorder;
use crate::trace::recorder::fingerprints::TaskFingerprint;

/// The task every scenario runs.
pub(super) const TASK: &str = "app#check";

/// A committed repository with a recorder watching tasks run in it.
pub(super) struct TracedRepository {
    /// Keeps the repository on disk.
    dir: TempDir,
    /// Keeps the shim logs on disk.
    scratch: TempDir,
    /// The recorder under test.
    pub(super) recorder: Arc<TraceRecorder>,
    /// Receives the traces the recorder finishes.
    arriving: Mutex<UnboundedReceiver<RecordedTrace>>,
}

/// The outcome of one task under the watch.
pub(super) struct TracedRun {
    /// The trace, with its hazards.
    pub(super) recorded: RecordedTrace,
}

impl TracedRun {
    /// The blob id of the repository file the task read, as text.
    pub(super) fn find_blob(&self, path: &str) -> Option<String> {
        let mut reads = self.recorded.trace.read_files();
        let found = reads.find(|(read, _)| *read == path);
        found.map(|(_, blob)| blob.to_string())
    }

    /// Whether the task read the repository file.
    pub(super) fn has_read(&self, path: &str) -> bool {
        self.find_blob(path).is_some()
    }

    /// Whether the task probed the repository path and found it missing.
    pub(super) fn has_absent(&self, path: &str) -> bool {
        self.recorded
            .trace
            .absent_paths()
            .any(|absent| absent == path)
    }

    /// Whether the task ran the program.
    pub(super) fn has_run(&self, path: &str) -> bool {
        let mut programs = self.recorded.trace.executed_programs();
        programs.any(|program| program == path)
    }

    /// The names the task saw when it listed the repository directory.
    pub(super) fn list_names(&self, path: &str) -> Option<Vec<&str>> {
        let mut listed = self.recorded.trace.listed_directories();
        let found = listed.find(|(directory, _)| *directory == path);
        found.map(|(_, names)| names)
    }
}

impl TracedRepository {
    /// Writes `files` into a new repository, commits those named in `tracked`,
    /// and opens a recorder on it.
    pub(super) fn open(files: &[(&str, &str)], tracked: &[&str]) -> Self {
        Self::open_tracing(files, tracked, &[])
    }

    /// Opens the repository as `open` does, with a recorder that traces only
    /// the tasks named `tasks`, or every task when empty.
    pub(super) fn open_tracing(
        files: &[(&str, &str)],
        tracked: &[&str],
        tasks: &[&str],
    ) -> Self {
        Self::open_configured(files, tracked, tasks, None)
    }

    /// Opens the repository as `open` does, for a runner whose tool cache is
    /// `tool_cache`.
    pub(super) fn open_with_tool_cache(
        files: &[(&str, &str)],
        tool_cache: Option<&Path>,
    ) -> Self {
        Self::open_configured(files, &[], &[], tool_cache)
    }

    /// Opens the repository with every setting named.
    fn open_configured(
        files: &[(&str, &str)],
        tracked: &[&str],
        tasks: &[&str],
        tool_cache: Option<&Path>,
    ) -> Self {
        let dir = tempfile::tempdir().expect("a temporary directory");
        let scratch = tempfile::tempdir().expect("a scratch directory");
        run_git(dir.path(), &["init", "-q"]);
        for (path, text) in files {
            Self::write_file(dir.path(), path, text);
        }
        for path in tracked {
            run_git(dir.path(), &["add", "-f", path]);
        }
        commit_all_tracked(dir.path());
        let shim = TestShim::build_test_shim().expect("the shim builds");
        let settings = TraceSettings {
            tasks: tasks.iter().map(|name| (*name).into()).collect(),
            run: RunId(7),
            attempt: RunAttempt(1),
            shard: ShardName::from("linux-1"),
            shim: Some(shim.to_path_buf()),
            scratch: scratch.path().to_path_buf(),
            tool_cache: tool_cache.map(Path::to_path_buf),
        };
        let (recorder, arriving) = open_keyed_recorder(dir.path(), settings);
        Self {
            dir,
            scratch,
            recorder,
            arriving: Mutex::new(arriving),
        }
    }

    /// The repository's root directory.
    pub(super) fn root(&self) -> &Path {
        self.dir.path()
    }

    /// Writes one file, with its directories.
    pub(super) fn write_file(root: &Path, path: &str, text: &str) {
        let target = root.join(path);
        std::fs::create_dir_all(target.parent().expect("a parent"))
            .expect("directories");
        std::fs::write(&target, text).expect("a file");
    }

    /// Closes the recorder and lists every trace it sent that no run took.
    pub(super) fn close_and_drain(&self) -> Vec<RecordedTrace> {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        runtime.block_on(self.recorder.close_traces());
        let mut arriving = self.arriving.lock().expect("an unpoisoned lock");
        std::iter::from_fn(|| arriving.try_recv().ok()).collect()
    }

    /// Removes the directory that the shim logs go under.
    pub(super) fn remove_scratch(&self) {
        std::fs::remove_dir_all(self.scratch.path())
            .expect("a removable directory");
    }

    /// Makes the file at `path` executable, pointing a `#!/bin/sh` line at
    /// the `sh` on the search path, since the Nix sandbox's `/bin/sh` is
    /// static.
    pub(super) fn make_executable(&self, path: &str) {
        let target = self.dir.path().join(path);
        let shell = std::process::Command::new("sh")
            .args(["-c", "command -v sh"])
            .output()
            .expect("sh starts");
        let shell = String::from_utf8(shell.stdout).expect("utf-8 path");
        let script = std::fs::read_to_string(&target).expect("script");
        let script =
            script.replacen("#!/bin/sh", &format!("#!{}", shell.trim_end()), 1);
        std::fs::write(&target, script).expect("rewrite");
        let mut permissions =
            std::fs::metadata(&target).expect("metadata").permissions();
        permissions.set_mode(0o755);
        std::fs::set_permissions(&target, permissions).expect("permissions");
    }

    /// Makes a named pipe at each of `names` in the repository root.
    pub(super) fn make_fifos(&self, names: &[&str]) {
        for name in names {
            let made = std::process::Command::new("mkfifo")
                .arg(self.dir.path().join(name))
                .status()
                .expect("mkfifo starts");
            assert!(made.success());
        }
    }

    /// Writes a line to the pipe `go`, which a waiting process reads, then
    /// reads the line it writes to the pipe `done`.
    pub(super) fn pass_through_fifos(&self, go: &str, done: &str) -> String {
        self.write_fifo(go);
        self.read_fifo(done)
    }

    /// Writes a line to the pipe `name`, waiting for its reader.
    pub(super) fn write_fifo(&self, name: &str) {
        std::fs::write(self.dir.path().join(name), "go\n").expect("a reader");
    }

    /// Reads the line a process writes to the pipe `name`.
    pub(super) fn read_fifo(&self, name: &str) -> String {
        std::fs::read_to_string(self.dir.path().join(name))
            .expect("a writer")
            .trim()
            .to_owned()
    }

    /// Writes `text` to `path` in the repository from outside the task.
    pub(super) fn write_file_now(&self, path: &str, text: &str) {
        Self::write_file(self.dir.path(), path, text);
    }

    /// Links `from` to `target`, creating the directories of `from`.
    pub(super) fn link_file(&self, target: &str, from: &str) {
        let at = self.dir.path().join(from);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("dirs");
        std::os::unix::fs::symlink(target, at).expect("a link");
    }

    /// Builds the command of `program` and `args`, run in the repository root,
    /// and puts it under the watch as the scenario's task.
    pub(super) fn watch_command(
        &self,
        program: &str,
        args: &[&str],
    ) -> Command {
        let mut command = Command::new(program);
        command.args(args);
        command.current_dir(
            AbsoluteSystemPathBuf::try_from(self.dir.path())
                .expect("an absolute path"),
        );
        self.recorder.watch_task(
            &TASK.parse::<TaskKey>().expect("a task"),
            &mut command,
        );
        command
    }

    /// Runs `script` under `sh` in the repository root, watched, and returns
    /// what it printed and its trace.
    pub(super) fn run_script(&self, script: &str) -> TracedRun {
        let command = self.watch_command("sh", &["-c", script]);
        let output = std::process::Command::from(command)
            .output()
            .expect("the script runs");
        self.finish_run(&output)
    }

    /// Finishes the task after its command exited and collects its trace.
    pub(super) fn finish_run(
        &self,
        output: &std::process::Output,
    ) -> TracedRun {
        let task = TASK.parse::<TaskKey>().expect("a task");
        self.recorder.finish_task(&task, output.status.success());
        let recorded = self
            .arriving
            .lock()
            .expect("an unpoisoned lock")
            .blocking_recv()
            .expect("the recorder sends the task's trace");
        TracedRun { recorded }
    }
}

/// The traces a recorder sends.
type Arriving = UnboundedReceiver<RecordedTrace>;

/// Opens a recorder on `root`, with the scenarios' task keyed as turbo's
/// hashing would key it.
fn open_keyed_recorder(
    root: &Path,
    settings: TraceSettings,
) -> (Arc<TraceRecorder>, Arriving) {
    let (finished, arriving) = unbounded_channel();
    let tracing = ShardTracing { settings, finished };
    let recorder = TraceRecorder::open_recorder(root, tracing);
    let recorder = recorder.expect("the recorder opens");
    let fingerprint = TaskFingerprint {
        hash: None,
        basis: Some(TaskBasis {
            definition: ShortHash::from("abcd1234"),
            global_inputs: ShortHash::from("g"),
            global: ShortHash::from("g"),
            external: None,
            env: std::collections::BTreeMap::new(),
        }),
    };
    let task = TASK.parse::<TaskKey>().expect("a task");
    recorder.hashes.0.set([(task, fingerprint)].into()).ok();
    (recorder, arriving)
}

/// Runs `git` with `args` in `dir`, and fails the test when it fails.
fn run_git(dir: &Path, args: &[&str]) {
    let status = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .status()
        .expect("git starts");
    assert!(status.success(), "git {} failed", args.join(" "));
}

/// Commits what is staged, and the untracked files stay out.
fn commit_all_tracked(dir: &Path) {
    let staged = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["diff", "--cached", "--quiet"])
        .status()
        .expect("git starts");
    if !staged.success() {
        run_git(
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
        );
    }
}
