//! A workspace written and committed to disk, cloned, and a shard run in the
//! clone as a GitHub runner would run it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use httpmock::{Method, Mock};
use tempfile::TempDir;
use turboshard_plan::{
    CacheForce, CapFlag, CapName, MatrixEntry, RunAttempt, RunId, TaskKey,
};
use turboshard_turbo::{
    AbsoluteSystemPathBuf, GraphWalk, LoadOptions, PackageManagerCheck,
    RemoteCache, RunKey, TaskGraph, TurboSettings,
};

use crate::commands::commands_tests::helpers::{
    MockCase, PnpmRoot, build_matrix_entry, clone_repository, init_and_commit,
    run_case_on_runtime,
};
use crate::commands::run::shard::{ShardRun, ShardVerdict};
use crate::commands::{PlanInputs, RunInputs};
use crate::environment::{JsonInput, ProcessEnvironment};

/// The config that every workspace carries.
const CONFIG: &str = r"tasks: [check]
pools:
  linux:
    runs-on: ubuntu-latest
    has: [linux]
capabilities:
  boom:
    steps:
      - run: echo BOOM; exit 1
  fine:
    steps:
      - run: echo FINE=1 >> $GITHUB_ENV
cancel-on-failure: [pull_request]
";

/// The `turbo.json` that every workspace shares.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "check": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// The variables of a runner's step that no case changes.
const STEP_VARIABLES: [(&str, &str); 10] = [
    ("GITHUB_ACTIONS", "true"),
    ("GITHUB_SERVER_URL", "https://github.com"),
    ("GITHUB_RUN_ATTEMPT", "1"),
    ("GITHUB_WORKFLOW_REF", "o/r/.github/workflows/ci.yml@main"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_REF", "refs/heads/main"),
    ("GITHUB_REF_NAME", "main"),
    ("RUNNER_OS", "Linux"),
    ("RUNNER_ARCH", "X64"),
    ("INPUT_GITHUB-TOKEN", "run-token"),
];

/// The runner's files, each beside the checkout under the name it is given.
const STEP_FILES: [(&str, &str); 8] = [
    ("GITHUB_EVENT_PATH", "event.json"),
    ("GITHUB_OUTPUT", "output"),
    ("GITHUB_STEP_SUMMARY", "summary"),
    ("GITHUB_ENV", "env"),
    ("GITHUB_PATH", "path"),
    ("GITHUB_STATE", "state"),
    ("RUNNER_TEMP", "runner-temp"),
    ("RUNNER_TOOL_CACHE", "tool-cache"),
];

/// How the `check` script of a package ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Check {
    /// The script succeeds.
    Pass,
    /// The script prints a failure line and exits with code 1.
    Fail,
}

/// What the tasks of a package need.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Need {
    /// The tasks need no setup.
    Nothing,
    /// The tasks need a setup that fails.
    Boom,
    /// The tasks need a setup that works.
    Fine,
}

/// One package of a workspace.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Package {
    /// How the `check` script of the package ends.
    check: Check,
    /// What the tasks of the package need.
    need: Need,
}

/// A package whose script passes and whose tasks need nothing.
pub(crate) const PASS: Package = Package {
    check: Check::Pass,
    need: Need::Nothing,
};

/// A package whose script fails and whose tasks need nothing.
pub(crate) const FAIL: Package = Package {
    check: Check::Fail,
    need: Need::Nothing,
};

/// A package whose script passes and whose tasks need the failing setup.
pub(crate) const NEEDS_BOOM: Package = Package {
    check: Check::Pass,
    need: Need::Boom,
};

/// A package whose script passes and whose tasks need the working setup.
pub(crate) const NEEDS_FINE: Package = Package {
    check: Check::Pass,
    need: Need::Fine,
};

/// The event that the run is for; the config lists `pull_request` in
/// `cancel-on-failure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunEvent {
    /// A pull request, which the config lists.
    Listed,
    /// A push, which the config does not list.
    Unlisted,
}

/// What GitHub answers to a cancel request.
#[derive(Debug, Clone, Copy)]
pub(crate) enum CancelAnswer {
    /// GitHub accepts the cancel request.
    Accepted,
    /// GitHub refuses the cancel request.
    Refused,
    /// The run was already finished.
    Done,
}

/// Where an edit lands in a package.
#[derive(Debug, Clone, Copy)]
pub(crate) enum EditPlace {
    /// A file under `src`, which every task hashes.
    Input,
    /// A file that no task lists as an input.
    Outside,
}

/// A committed workspace, a clone of it, and the mock that the run talks to.
pub(crate) struct RunCase {
    /// The directory that holds the committed workspace.
    origin: TempDir,
    /// The directory that holds the clone, where shards run.
    clone: TempDir,
    /// The mock case that the workspace and run belong to.
    mock: MockCase,
    /// The number of packages of the workspace.
    packages: usize,
}

impl RunCase {
    /// Writes and commits a workspace of `packages`, then clones it.
    pub(crate) fn open(packages: &[Package]) -> Self {
        let mock = MockCase::open_mock_case();
        let origin = tempfile::tempdir().expect("a temporary directory");
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config: CONFIG,
            packages: packages.len(),
        };
        shared
            .write_shared_files(origin.path())
            .expect("the root files");
        packages.iter().enumerate().for_each(|(at, package)| {
            let name = mock.package_name(at);
            package.write_package(origin.path(), at, &name);
        });
        init_and_commit(origin.path()).expect("a committed workspace");
        let clone = tempfile::tempdir().expect("a temporary directory");
        clone_repository(origin.path(), &clone.path().join("clone"))
            .expect("a clone");
        Self {
            origin,
            clone,
            mock,
            packages: packages.len(),
        }
    }

    /// Gives the checkout that shards run in.
    pub(crate) fn checkout_root(&self) -> PathBuf {
        self.clone.path().join("clone")
    }

    /// Gives the tasks of the packages at `places`.
    pub(crate) fn tasks(&self, places: &[usize]) -> BTreeSet<TaskKey> {
        places
            .iter()
            .map(|at| TaskKey {
                package: self.mock.package_name(*at).as_str().into(),
                task: "check".into(),
            })
            .collect()
    }

    /// Builds the entry of a shard that runs every task, with the hashes that
    /// turbo gives the committed workspace and the setups that it `needs`.
    pub(crate) fn entry(&self, needs: &[(&str, CapFlag)]) -> MatrixEntry {
        let root = AbsoluteSystemPathBuf::try_from(self.origin.path())
            .expect("an absolute path");
        let options = LoadOptions {
            tasks: vec![String::from("check")],
            walk: GraphWalk::Shared,
            affected_base: None,
            settings: self.turbo_settings(),
            package_manager: PackageManagerCheck::Required,
            staging: self.origin.path().to_path_buf(),
        };
        let loaded = run_case_on_runtime(TaskGraph::load_graph(root, options))
            .expect("the runtime runs")
            .expect("the graph loads");
        let tasks = (0..self.packages)
            .flat_map(|at| self.tasks(&[at]))
            .map(|id| {
                loaded.graph.tasks.find_task(&id).map_or_else(
                    || panic!("task {id} is in the graph"),
                    |task| turboshard_plan::MatrixTask {
                        id: id.clone(),
                        seconds: std::time::Duration::from_secs(1),
                        hash: task.hash.clone(),
                        env: std::collections::BTreeMap::new(),
                    },
                )
            })
            .collect();
        let needs = needs
            .iter()
            .map(|(name, flag)| (CapName::from(*name), *flag))
            .collect();
        build_matrix_entry(tasks, needs)
    }

    /// Edits a file of package `at` in the checkout, without committing it.
    pub(crate) fn edit(&self, at: usize, place: EditPlace) {
        let package = self.checkout_root().join(format!("packages/p{at}"));
        let file = match place {
            EditPlace::Input => package.join("src/index.txt"),
            EditPlace::Outside => package.join("NOTES.md"),
        };
        let mut text = fs::read_to_string(&file).expect("a written file");
        text.push_str("edited\n");
        fs::write(file, text).expect("an edited file");
    }

    /// Runs `entry` in the checkout as a push, which the config does not list.
    pub(crate) fn run_pushed(
        &self,
        entry: &MatrixEntry,
    ) -> eyre::Result<ShardVerdict> {
        self.run_with(entry, self.runner_variables(RunEvent::Unlisted))
    }

    /// Runs `entry` in the checkout as the step that `event` starts.
    pub(crate) fn run_event(
        &self,
        entry: &MatrixEntry,
        event: RunEvent,
    ) -> eyre::Result<ShardVerdict> {
        self.run_with(entry, self.runner_variables(event))
    }

    /// Runs `entry` in the checkout with the step's `variables`.
    pub(crate) fn run_with(
        &self,
        entry: &MatrixEntry,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<ShardVerdict> {
        let own = [
            (
                "GITHUB_WORKSPACE",
                self.checkout_root().display().to_string(),
            ),
            ("PATH", String::from(env!("PATH"))),
            ("TURBOSHARD_NODE", String::from("node")),
            (
                "TURBOSHARD_ACTION_DIR",
                String::from(env!("TURBOSHARD_ACTION_DIR")),
            ),
        ];
        let own = own.map(|(name, value)| (String::from(name), value));
        let pairs = self.mock.turbo_team_values().into_iter().chain(own);
        let environment =
            ProcessEnvironment::from_pairs(pairs.chain(variables))?;
        let inputs = RunInputs {
            config: Some(PlanInputs::default_config()),
            force: Some(CacheForce::Off),
            shard: JsonInput(entry.clone()),
        };
        let shard = async {
            ShardRun::new(&inputs, &environment)?.execute_shard().await
        };
        run_case_on_runtime(shard).expect("the runtime runs")
    }

    /// Reads back the tasks that the shard of `entry` stored as failed, if it
    /// stored a list.
    pub(crate) fn stored_failures(
        &self,
        entry: &MatrixEntry,
    ) -> Option<BTreeSet<TaskKey>> {
        let key = RunKey {
            repository: self.mock.repository_name(),
            run: RunId(self.run_number()),
            attempt: RunAttempt(1),
        };
        let staging = self.clone.path().join("read-back");
        fs::create_dir_all(&staging).expect("a staging directory");
        let settings = self.turbo_settings();
        let list = run_case_on_runtime(async {
            let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
            cache.read_failed(&key, &entry.name).await
        })
        .expect("the runtime runs")
        .expect("the cache answers");
        list.map(|records| records.into_iter().map(|r| r.task).collect())
    }

    /// Answers the cancel request of the run as `answer` says.
    pub(crate) fn serve_cancel(&self, answer: CancelAnswer) -> Mock<'static> {
        let path = format!(
            "/repos/{}/actions/runs/{}/cancel",
            self.mock.repository_name(),
            self.run_number()
        );
        let status = match answer {
            CancelAnswer::Accepted => 202,
            CancelAnswer::Refused => 403,
            CancelAnswer::Done => 409,
        };
        MockCase::github_mock().mock(|when, then| {
            when.method(Method::POST).path(path);
            then.status(status);
        })
    }

    /// Gives the variables of a runner's step for `event`, in the checkout.
    pub(crate) fn runner_variables(
        &self,
        event: RunEvent,
    ) -> Vec<(String, String)> {
        let event_name = match event {
            RunEvent::Listed => "pull_request",
            RunEvent::Unlisted => "push",
        };
        let own = [
            ("GITHUB_REPOSITORY", self.mock.repository_name()),
            ("GITHUB_API_URL", MockCase::github_mock().base_url()),
            ("GITHUB_RUN_ID", self.run_number().to_string()),
            ("GITHUB_EVENT_NAME", event_name.to_owned()),
        ];
        let fixed = STEP_VARIABLES.map(|(var, value)| (var, value.to_owned()));
        let file = |name: &str| {
            self.checkout_root()
                .with_file_name(name)
                .display()
                .to_string()
        };
        let files = STEP_FILES.map(|(var, name)| (var, file(name)));
        let all = own.into_iter().chain(fixed).chain(files);
        all.map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// Gives the number of the run, which no other case shares.
    fn run_number(&self) -> u64 {
        u64::try_from(self.mock.0)
            .unwrap_or_default()
            .saturating_add(1000)
    }

    /// Gives the cache settings that make the mock treat the run as this case.
    fn turbo_settings(&self) -> TurboSettings {
        self.mock.turbo_team_values().into_iter().collect()
    }
}

impl Package {
    /// Writes the package's manifest, `turbo.json` and sources under `root`.
    fn write_package(self, root: &Path, at: usize, name: &str) {
        let directory = root.join("packages").join(format!("p{at}"));
        fs::create_dir_all(directory.join("src")).expect("a source directory");
        let files = [
            ("src/index.txt", format!("package {at}\n")),
            ("NOTES.md", String::from("notes\n")),
            ("package.json", self.manifest(name)),
        ];
        for (file, text) in &files {
            fs::write(directory.join(file), text).expect("a package file");
        }
        let tag = match self.need {
            Need::Nothing => None,
            Need::Boom => Some("needs:boom"),
            Need::Fine => Some("needs:fine"),
        };
        if let Some(tag) = tag {
            let turbo =
                format!("{{\"extends\":[\"//\"],\"tags\":[\"{tag}\"]}}\n");
            fs::write(directory.join("turbo.json"), turbo)
                .expect("a package turbo.json");
        }
    }

    /// Gives the package's `package.json` with the script its check runs.
    fn manifest(self, name: &str) -> String {
        let script = match self.check {
            Check::Pass => "mkdir -p out && echo ok > out/ok.txt",
            Check::Fail => "echo FAIL boom; exit 1",
        };
        serde_json::json!({
            "name": name,
            "version": "1.0.0",
            "scripts": { "check": script },
        })
        .to_string()
    }
}
