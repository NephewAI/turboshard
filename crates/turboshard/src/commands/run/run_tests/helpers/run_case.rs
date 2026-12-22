//! A workspace written and committed to disk, cloned, and a shard run in the
//! clone as a GitHub runner would run it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use httpmock::{Method, Mock};
use serde::Serialize;
use tempfile::TempDir;
use turboshard_plan::{
    CacheForce, CapFlag, CapName, JobGroup, MatrixEntry, MatrixTask,
    PlanLocation, PlanStore, RoutedShard, RunAttempt, ShardList, TaskKey,
    TaskPromotion,
};
use turboshard_setups::protocol::{EntryFile, NameComparison};
use turboshard_turbo::{
    AbsoluteSystemPathBuf, GitHead, GraphWalk, LoadOptions, LoadedGraph,
    TaskGraph, TestShim, TraceBytes, TraceFindings, TraceJudging,
    TurboSettings,
};

use crate::commands::commands_tests::helpers::{
    PnpmRoot, build_matrix_entry, clone_repository, init_and_commit,
    run_case_on_runtime,
};
use crate::commands::run::shard::ShardRun;
use crate::commands::stored::{PartLimits, RecentShards, TraceStore};
use crate::commands::{
    CheckoutSetInputs, CheckoutWorkspace, PlanInputs, RunInputs, StoredPlan,
};
use crate::environment::{JsonInput, ProcessEnvironment};
use crate::lib_tests::helpers::actions_cache::StoreMocks;
use crate::lib_tests::helpers::build_hosted_plan_step;
use crate::lib_tests::helpers::mock_github::MockGithub;

/// The config that every workspace carries.
pub(crate) const CONFIG: &str = r#"tasks: [check]
pools:
  linux:
    runs-on: ubuntu-latest
    has: [linux]
capabilities:
  pm:
    steps:
      - run: |
          mkdir -p "$RUNNER_TEMP/pm"
          cat > "$RUNNER_TEMP/pm/pnpm" <<'SCRIPT'
          #!/bin/sh
          echo "$@" >> "$(dirname "$0")/calls"
          SCRIPT
          chmod +x "$RUNNER_TEMP/pm/pnpm"
          echo "$RUNNER_TEMP/pm" >> "$GITHUB_PATH"
  boom:
    steps:
      - run: echo BOOM; exit 1
  late:
    steps:
      - run: >-
          if [ -f "$GITHUB_WORKSPACE/packages/p0/out/ok.txt" ];
          then echo after > "$RUNNER_TEMP/late";
          else echo before > "$RUNNER_TEMP/late"; fi
  fine:
    steps:
      - run: echo FINE=1 >> $GITHUB_ENV
cancel-on-failure: [pull_request]
"#;

/// The `turbo.json` that every workspace shares.
const TURBO_JSON: &str = r#"{
  "tasks": {
    "check": { "inputs": ["src/**", "package.json"], "outputs": ["out/**"] }
  }
}
"#;

/// The variables of a runner's step that no case changes.
const STEP_VARIABLES: [(&str, &str); 12] = [
    ("GITHUB_JOB", "plan"),
    ("GITHUB_ACTION", "__run"),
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
const STEP_FILES: [(&str, &str); 6] = [
    ("GITHUB_EVENT_PATH", "event.json"),
    ("GITHUB_OUTPUT", "output"),
    ("GITHUB_STEP_SUMMARY", "summary"),
    ("GITHUB_PATH", "path"),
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
    /// The script sleeps for three seconds, then succeeds.
    Slow,
    /// The script succeeds once [`RunCase::release_waiting`] is called.
    Waits,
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
    /// The tasks need the setup that provides the package manager.
    Pm,
    /// The tasks are tagged to end before the `late` setup starts.
    BeforeLate,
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

/// A package whose script takes three seconds and whose tasks need nothing.
pub(crate) const SLOW: Package = Package {
    check: Check::Slow,
    need: Need::Nothing,
};

/// A package whose script waits to be released and whose tasks need nothing.
pub(crate) const WAITS: Package = Package {
    check: Check::Waits,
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

/// A package whose script passes and whose tasks need the setup that provides
/// the package manager.
pub(crate) const NEEDS_PM: Package = Package {
    check: Check::Pass,
    need: Need::Pm,
};

/// A package whose script takes three seconds and whose tasks end before the
/// `late` setup starts.
pub(crate) const SLOW_BEFORE_LATE: Package = Package {
    check: Check::Slow,
    need: Need::BeforeLate,
};

/// A package whose script fails and whose tasks end before the `late` setup
/// starts.
pub(crate) const FAIL_BEFORE_LATE: Package = Package {
    check: Check::Fail,
    need: Need::BeforeLate,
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
    mock: MockGithub,
    /// The number of packages of the workspace.
    packages: usize,
}

impl RunCase {
    /// Writes and commits a workspace of `packages`, then clones it.
    pub(crate) fn open(packages: &[Package]) -> Self {
        Self::open_with_config(packages, CONFIG)
    }

    /// Writes and commits a workspace of `packages` whose config is `config`,
    /// then clones it.
    pub(crate) fn open_with_config(packages: &[Package], config: &str) -> Self {
        let mock = MockGithub::open_case();
        let origin = tempfile::tempdir().expect("a temporary directory");
        let shared = PnpmRoot {
            turbo_json: TURBO_JSON,
            config,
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

    /// Builds the entry of a shard that runs every task, earlier packages
    /// first, with the hashes that turbo gives the committed workspace and the
    /// setups that it `needs`.
    pub(crate) fn entry(&self, needs: &[(&str, CapFlag)]) -> MatrixEntry {
        let loaded = self.load_graph();
        let tasks = (0..self.packages)
            .flat_map(|at| self.tasks(&[at]))
            .zip((1..=self.packages).rev())
            .map(|(id, rank)| MatrixTask {
                hash: loaded.graph.tasks.find_task(&id).unwrap().hash.clone(),
                parts: loaded.graph.tasks.find_task(&id).unwrap().parts.clone(),
                id,
                rank: Duration::from_secs(u64::try_from(rank).unwrap()),
                promotion: TaskPromotion::default(),
                env: BTreeMap::new(),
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
    pub(crate) fn run_pushed(&self, entry: &MatrixEntry) -> eyre::Result<()> {
        self.run_with(entry, self.runner_variables(RunEvent::Unlisted))
    }

    /// Runs `entry` in the checkout as the step that `event` starts.
    pub(crate) fn run_event(
        &self,
        entry: &MatrixEntry,
        event: RunEvent,
    ) -> eyre::Result<()> {
        self.run_with(entry, self.runner_variables(event))
    }

    /// Runs `entry` in the checkout as a push whose `PATH` has no `pnpm`.
    pub(crate) fn run_without_package_manager(
        &self,
        entry: &MatrixEntry,
    ) -> eyre::Result<()> {
        let kept = env!("PATH")
            .split(':')
            .filter(|directory| !Path::new(directory).join("pnpm").exists())
            .collect::<Vec<_>>()
            .join(":");
        let mut variables = self.runner_variables(RunEvent::Unlisted);
        variables.push((String::from("PATH"), kept));
        self.run_with(entry, variables)
    }

    /// Reads the arguments that the `pm` setup's package manager was called
    /// with, one call per line, or `None` when it never ran.
    pub(crate) fn read_package_manager_calls(&self) -> Option<String> {
        let temp = self.checkout_root().with_file_name("runner-temp");
        fs::read_to_string(temp.join("pm/calls")).ok()
    }

    /// Reads what the `late` setup found when it started, or `None` when it
    /// never started.
    pub(crate) fn read_late_marker(&self) -> Option<String> {
        let temp = self.checkout_root().with_file_name("runner-temp");
        fs::read_to_string(temp.join("late")).ok()
    }

    /// Loads turbo's graph of the committed workspace.
    pub(crate) fn load_graph(&self) -> LoadedGraph {
        let root = AbsoluteSystemPathBuf::try_from(self.origin.path())
            .expect("an absolute path");
        let options = LoadOptions {
            tasks: vec![String::from("check")],
            walk: GraphWalk::Shared,
            affected_base: None,
            settings: self.turbo_settings(),
            staging: self.origin.path().to_path_buf(),
            connections: None,
        };
        run_case_on_runtime(TaskGraph::load_graph(root, options))
            .expect("the runtime runs")
            .expect("the graph loads")
    }

    /// Builds the entry of a shard that runs every task and holds the `late`
    /// setup back for the tasks of the packages at `held`.
    pub(crate) fn entry_holding_late(&self, held: &[usize]) -> MatrixEntry {
        let mut entry = self.entry(&[("late", CapFlag::On)]);
        entry.holds.insert(CapName::from("late"), self.tasks(held));
        entry
    }

    /// Removes the outputs of package `at` and the `late` marker, so that the
    /// next run starts from the cache.
    pub(crate) fn clear_outputs(&self, at: usize) {
        let out = self.checkout_root().join(format!("packages/p{at}/out"));
        fs::remove_dir_all(out).expect("an outputs directory");
        let temp = self.checkout_root().with_file_name("runner-temp");
        fs::remove_file(temp.join("late")).expect("a marker");
    }

    /// Tells whether the `check` script of package `at` ran in the checkout.
    pub(crate) fn has_task_run(&self, at: usize) -> bool {
        let package = self.checkout_root().join(format!("packages/p{at}"));
        package.join("out/ok.txt").exists()
    }

    /// Opens what reads the traces of the shard that `entry` is.
    fn open_watch(
        &self,
        environment: &ProcessEnvironment,
        entry: &MatrixEntry,
        loaded: LoadedGraph,
    ) -> PlanWatch {
        let staging = tempfile::tempdir().expect("a temporary directory");
        let path = staging.path().to_owned();
        let store = environment.open_trace_store(PlanStore::Turbo, path);
        let run = &environment.guaranteed;
        PlanWatch {
            store: store.expect("a store"),
            recent: [RecentShards {
                run: run.run_id,
                attempt: run.run_attempt,
                shards: vec![entry.name.clone()],
            }],
            root: self.checkout_root(),
            loaded,
            _staging: staging,
        }
    }

    /// Lets the scripts of [`WAITS`] packages end.
    fn release_waiting(&self) {
        let go = self.checkout_root().with_file_name("go");
        fs::write(go, "").expect("the release file");
    }

    /// Runs `entry` with every trace in a part of its own, and reads the
    /// stored traces as a plan does while the run still has a [`WAITS`] task
    /// to finish. Gives what that found once it holds the task `wanted`, or
    /// after half a minute, then releases the task and ends the run.
    pub(crate) fn read_traces_midway(
        &self,
        entry: &MatrixEntry,
        wanted: &TaskKey,
    ) -> (TraceFindings, eyre::Result<()>) {
        let variables = self.runner_variables(RunEvent::Unlisted);
        let environment = self.build_environment(variables).expect("an env");
        let inputs =
            Self::build_inputs(entry, ShardList::Shards, PlanStore::Turbo);
        let loaded = self.load_graph();
        run_case_on_runtime(async {
            let watch = self.open_watch(&environment, entry, loaded);
            let workspace =
                CheckoutWorkspace::try_from(&environment).expect("a workspace");
            let mut shard =
                ShardRun::new(&inputs, entry.clone(), workspace, &environment)
                    .expect("a shard");
            shard.part_limits = ONE_TRACE_PARTS;
            let reading = async {
                let found = watch.read_until_held(wanted).await;
                self.release_waiting();
                found
            };
            let (ran, found) =
                futures::future::join(shard.execute_shard(), reading).await;
            (found, ran)
        })
        .expect("a runtime")
    }

    /// Runs `entry` in the checkout with the step's `variables`, handing the
    /// shard its entry as the plan job's stored plan would.
    pub(crate) fn run_with(
        &self,
        entry: &MatrixEntry,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        self.run_with_store(entry, PlanStore::Turbo, variables)
    }

    /// Runs `entry` as `run_with` does, with the shard routed to `store`.
    pub(crate) fn run_with_store(
        &self,
        entry: &MatrixEntry,
        store: PlanStore,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        let environment = self.build_environment(variables)?;
        let inputs = Self::build_inputs(entry, ShardList::Shards, store);
        let shard = async {
            let workspace = CheckoutWorkspace::try_from(&environment)?;
            ShardRun::new(&inputs, entry.clone(), workspace, &environment)?
                .execute_shard()
                .await
        };
        run_case_on_runtime(shard).expect("the runtime runs")
    }

    /// Runs the shard that `entry` is routed as, reading its entry from the
    /// plan that the cache holds, as a runner does.
    pub(crate) fn run_from_stored_plan(
        &self,
        entry: &MatrixEntry,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        self.run_listed(entry, ShardList::Shards, PlanStore::Turbo, variables)
    }

    /// Runs the shard that `entry` is routed as, reading its entry from the
    /// plan that `store` holds.
    pub(crate) fn run_from_store(
        &self,
        entry: &MatrixEntry,
        store: PlanStore,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        self.run_listed(entry, ShardList::Shards, store, variables)
    }

    /// Runs the shard that `entry` is routed as in `left`, reading its entry
    /// from the plan that the cache holds.
    pub(crate) fn run_left_from_stored_plan(
        &self,
        entry: &MatrixEntry,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        self.run_listed(entry, ShardList::Left, PlanStore::Turbo, variables)
    }

    /// Runs the shard that `entry` is routed as in `list`, reading its entry
    /// from the plan that `store` holds.
    fn run_listed(
        &self,
        entry: &MatrixEntry,
        list: ShardList,
        store: PlanStore,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<()> {
        let environment = self.build_environment(variables)?;
        let inputs = Self::build_inputs(entry, list, store);
        let shard = async {
            ShardRun::read_shard(&inputs, &environment)
                .await?
                .execute_shard()
                .await
        };
        run_case_on_runtime(shard).expect("the runtime runs")
    }

    /// Reads the `sparse` output of the `checkout-set` command for the shard
    /// that `routed` names, in an empty workspace.
    pub(crate) fn write_checkout_set(
        &self,
        routed: RoutedShard,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<String> {
        let environment = self.build_environment(variables)?;
        let inputs = CheckoutSetInputs {
            shard: JsonInput(routed),
        };
        let written = inputs.write_checkout_set(&environment);
        run_case_on_runtime(written).expect("the runtime runs")?;
        let path = self.checkout_root().with_file_name("output");
        let text = fs::read_to_string(path)?;
        let outputs: EntryFile = text.parse()?;
        let latest = outputs.latest_values(NameComparison::IgnoreCase);
        Ok(latest
            .get("sparse")
            .map(ToString::to_string)
            .unwrap_or_default())
    }

    /// Stores a plan of `shards` in the cache as the plan job of attempt
    /// `attempt` does.
    pub(crate) fn store_plan(
        &self,
        shards: &[MatrixEntry],
        attempt: u32,
    ) -> eyre::Result<()> {
        let at = Self::locate_plan(attempt, PlanStore::Turbo);
        self.store_plan_at(shards, &at)
    }

    /// Stores a plan of `shards` where `at` says the plan job stored it.
    pub(crate) fn store_plan_at(
        &self,
        shards: &[MatrixEntry],
        at: &PlanLocation,
    ) -> eyre::Result<()> {
        let shards = shards.to_vec();
        let plan = StoredPlan {
            shards,
            ..StoredPlan::default()
        };
        self.store_whole_plan(&plan, at)
    }

    /// Stores a plan whose only shards are the `left` ones of `shards`.
    pub(crate) fn store_left_plan(
        &self,
        left: &[MatrixEntry],
        attempt: u32,
    ) -> eyre::Result<()> {
        let left = left.to_vec();
        let plan = StoredPlan {
            left,
            ..StoredPlan::default()
        };
        self.store_whole_plan(
            &plan,
            &Self::locate_plan(attempt, PlanStore::Turbo),
        )
    }

    /// Stores text that is not a plan under the run's attempt `attempt`.
    pub(crate) fn store_unreadable_plan(
        &self,
        attempt: u32,
    ) -> eyre::Result<()> {
        self.store_whole_plan(
            &"not a plan",
            &Self::locate_plan(attempt, PlanStore::Turbo),
        )
    }

    /// Gives the variables of a step that has the case's Actions cache.
    pub(crate) fn actions_variables(&self) -> Vec<(String, String)> {
        let mut variables = self.runner_variables(RunEvent::Unlisted);
        variables.extend(self.mock.actions_cache_values());
        variables
    }

    /// Serves the Actions cache entry of the run's plan as `shards`.
    pub(crate) fn serve_actions_plan(&self, shards: &[MatrixEntry]) {
        let plan = StoredPlan {
            shards: shards.to_vec(),
            ..StoredPlan::default()
        };
        self.serve_actions_text(&serde_json::to_string(&plan).unwrap());
    }

    /// Serves the Actions cache's store of entries whose names start with
    /// `prefix`, which each hold a trace.
    pub(crate) fn serve_trace_store(&self, prefix: &str) -> StoreMocks {
        self.mock
            .serve_actions_cache_store_named(prefix, "\"identity\"")
    }

    /// Serves the Actions cache entry of the run's plan as `text`.
    pub(crate) fn serve_actions_text(&self, text: &str) {
        self.mock.serve_actions_cache_hit(text);
    }

    /// Serves the Actions cache as holding no entry of the run's plan.
    pub(crate) fn serve_actions_miss(&self) {
        self.mock.serve_actions_cache_miss();
    }

    /// Serves the Actions cache as failing.
    pub(crate) fn serve_actions_failure(&self) {
        self.mock.serve_actions_cache_failure();
    }

    /// Stores `plan` in the cache where `at` says it is.
    fn store_whole_plan<Plan: Serialize + Sync>(
        &self,
        plan: &Plan,
        at: &PlanLocation,
    ) -> eyre::Result<()> {
        let variables = self.runner_variables(RunEvent::Unlisted);
        let environment = self.build_environment(variables)?;
        let key = environment.build_run_key_at(at);
        let storing = async {
            let temp = self.checkout_root().with_file_name("runner-temp");
            let cache = environment.connect_cache(temp)?;
            cache.put_plan(&key, plan).await?;
            cache.finish_uploads().await?;
            Ok::<(), eyre::Report>(())
        };
        run_case_on_runtime(storing).expect("the runtime runs")
    }

    /// Builds the routed shard of `entry`, as the plan job of attempt 1
    /// outputs it.
    pub(crate) fn route_entry(entry: &MatrixEntry) -> RoutedShard {
        Self::route_entry_in(entry, ShardList::Shards, PlanStore::Turbo)
    }

    /// Builds the routed shard of `entry` in `list` of the plan that `store`
    /// holds, with the group name that the matrix of that list gives.
    pub(crate) fn route_entry_in(
        entry: &MatrixEntry,
        list: ShardList,
        store: PlanStore,
    ) -> RoutedShard {
        let group = match list {
            ShardList::Shards => entry.group.clone(),
            ShardList::Left => JobGroup(format!("left-{}", entry.group)),
        };
        let at = Self::locate_plan(1, store);
        entry.route(group, list, &at)
    }

    /// Locates the plan that the hosted step's plan job stored in `attempt`.
    pub(crate) fn locate_plan(attempt: u32, store: PlanStore) -> PlanLocation {
        PlanLocation {
            attempt: RunAttempt(attempt),
            step: build_hosted_plan_step(),
            store,
        }
    }

    /// Builds the inputs of a `run` step for the shard that `entry` is.
    fn build_inputs(
        entry: &MatrixEntry,
        list: ShardList,
        store: PlanStore,
    ) -> RunInputs {
        RunInputs {
            config: Some(PlanInputs::default_config()),
            force: Some(CacheForce::Off),
            shard: JsonInput(Self::route_entry_in(entry, list, store)),
            needs_context: None,
            vars_context: None,
        }
    }

    /// Builds the environment of a step with `variables`, in the checkout.
    fn build_environment(
        &self,
        variables: Vec<(String, String)>,
    ) -> eyre::Result<ProcessEnvironment> {
        let own = [
            (
                "GITHUB_WORKSPACE",
                self.checkout_root().display().to_string(),
            ),
            ("PATH", String::from(env!("PATH"))),
            ("TURBOSHARD_NODE", String::from("node")),
            (
                "TURBOSHARD_TRACE_SHIM",
                TestShim::build_test_shim()
                    .expect("the shim builds")
                    .display()
                    .to_string(),
            ),
            (
                "TURBOSHARD_ACTION_DIR",
                String::from(env!("TURBOSHARD_ACTION_DIR")),
            ),
        ];
        let own = own.map(|(name, value)| (String::from(name), value));
        let pairs = self.mock.turbo_team_values().into_iter().chain(own);
        Ok(ProcessEnvironment::from_pairs(pairs.chain(variables))?)
    }

    /// Reads the tasks that the shard named in its `failed` output.
    pub(crate) fn reported_failures(&self) -> BTreeSet<TaskKey> {
        let path = self.checkout_root().with_file_name("output");
        let text = fs::read_to_string(path).unwrap_or_default();
        let outputs: EntryFile = text.parse().expect("an output file");
        let latest = outputs.latest_values(NameComparison::IgnoreCase);
        let failed = latest.get("failed").map(ToString::to_string);
        failed
            .unwrap_or_default()
            .split_whitespace()
            .map(|id| id.parse().expect("a task id"))
            .collect()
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
        MockGithub::serve_route(Method::POST, &path, |_, then| {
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
            ("GITHUB_API_URL", MockGithub::base_url()),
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
            Need::Pm => Some("needs:pm"),
            Need::BeforeLate => Some("before:late"),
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
            Check::Slow => "sleep 3 && mkdir -p out && echo ok > out/ok.txt",
            Check::Waits => {
                "until [ -e ../../../go ]; do sleep 0.05; done && \
                 mkdir -p out && echo ok > out/ok.txt"
            }
        };
        serde_json::json!({
            "name": name,
            "version": "1.0.0",
            "scripts": { "check": script },
        })
        .to_string()
    }
}

/// Limits that store every trace in a part of its own.
const ONE_TRACE_PARTS: PartLimits = PartLimits {
    traces: 1,
    bytes: TraceBytes(u64::MAX),
};

/// What a plan of a case's checkout reads the traces of its run with.
struct PlanWatch {
    /// The traces in the cache, staged apart from the shard's own.
    store: TraceStore,
    /// The run and shard to read.
    recent: [RecentShards; 1],
    /// The checkout.
    root: PathBuf,
    /// The graph of the workspace.
    loaded: LoadedGraph,
    /// Where the store stages what it fetches.
    _staging: TempDir,
}

impl PlanWatch {
    /// Reads the traces as a plan that missed `wanted` does, until they hold
    /// for it or half a minute passed.
    async fn read_until_held(&self, wanted: &TaskKey) -> TraceFindings {
        let missed = BTreeSet::from([wanted.clone()]);
        let began = Instant::now();
        loop {
            let judging = async {
                TraceJudging::list_judging(
                    GitHead::read_index(&self.root).ok(),
                    self.loaded.packages.clone(),
                    &self.loaded.graph.tasks,
                    &missed,
                )
            };
            let found =
                self.store.read_recent_traces(&self.recent, judging).await;
            let late = began.elapsed() > Duration::from_secs(30);
            if found.matched.contains_key(wanted) || late {
                return found;
            }
        }
    }
}
