//! A committed workspace with its own cache team and GitHub owner, and the
//! plans that run in it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::future::Future;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use serde_json::Value;
use tracing_subscriber::filter::LevelFilter;
use turboshard_plan::{
    EnvVar, MatrixEntry, PlanStore, RunAttempt, RunId, ShardName,
};
use turboshard_setups::protocol::{
    EntryFile, NameComparison, RunAnnotation, RunnerProtocol, SourceColumn,
    SourceLine,
};
use turboshard_turbo::{
    AbsoluteSystemPathBuf, BundleKey, BundlePart, CacheMock,
    CapabilityReadiness, ExportsFuture, RemoteCache, RunKey, SetupExports,
    ShardExit, ShardOptions, ShardSignals, ShardTurboRun, StoredTrace, Trace,
    TurboSettings,
};

use super::outcome::PlanOutcome;
use super::workspace::PlanWorkspace;
use crate::commands::PlanInputs;
use crate::commands::commands_tests::helpers::{
    clone_repository, commit_all, run_case_on_runtime,
};
use crate::commands::plan::file::store_plan_in_cache;
use crate::commands::stored::{PlanCache, TraceStore};
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::mock_github::MockGithub;
use crate::lib_tests::helpers::{
    CaptureBuffer, build_hosted_plan_step, hosted_step_variables,
};
use crate::logging::LoggingSetup;

/// How a case's plan is arranged: the run id, and the action inputs and
/// environment variables that go beyond the defaults.
pub(crate) struct PlanSetup {
    run: u64,
    vars: Vec<(String, String)>,
    caches: StepCaches,
}

/// The caches that a plan step can reach.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StepCaches {
    /// The turbo remote cache of the case's team.
    Turbo,
    /// The Actions cache service of the case.
    Actions,
    /// No cache but this machine's.
    Neither,
}

impl StepCaches {
    /// Gives the variables that reach these caches of `mock`'s case.
    fn read_variables(self, mock: MockGithub) -> Vec<(String, String)> {
        match self {
            Self::Turbo => mock.turbo_team_values(),
            Self::Actions => mock.actions_cache_values(),
            Self::Neither => Vec::new(),
        }
    }
}

/// Arranges a case and the plan that runs in it.
pub(crate) type Arrange = fn(&PlanCase, PlanSetup) -> PlanSetup;

impl PlanSetup {
    /// Creates a plan of run `run` with default inputs.
    pub(crate) const fn for_run(run: u64) -> Self {
        Self {
            run,
            vars: Vec::new(),
            caches: StepCaches::Turbo,
        }
    }

    /// Gives the step only the caches `caches` names.
    #[must_use]
    pub(crate) const fn with_caches(mut self, caches: StepCaches) -> Self {
        self.caches = caches;
        self
    }

    /// Adds an action input, which the step sees as `INPUT_<NAME>`.
    #[must_use]
    pub(crate) fn with_input(self, name: &str, value: &str) -> Self {
        self.with_variable(&format!("INPUT_{}", name.to_uppercase()), value)
    }

    /// Adds an environment variable.
    #[must_use]
    pub(crate) fn with_variable(mut self, name: &str, value: &str) -> Self {
        self.vars.push((name.to_owned(), value.to_owned()));
        self
    }
}

/// A failed plan: its report and the error annotations it raised.
#[derive(Debug)]
pub(crate) struct PlanFailure {
    pub(crate) report: eyre::Report,
    pub(crate) annotations: Vec<RunAnnotation>,
}

impl PlanFailure {
    /// Gives `file:line` of the first annotation that names a file.
    pub(crate) fn place(&self) -> Option<String> {
        let at = self.annotations.iter().find(|each| each.file.is_some())?;
        let line = at.line.as_ref()?.0;
        Some(format!("{}:{line}", at.file.as_ref()?))
    }
}

const FIXED_VARIABLES: [(&str, &str); 8] = [
    ("PATH", env!("PATH")),
    ("TURBOSHARD_NODE", "node"),
    ("TURBOSHARD_ACTION_DIR", env!("TURBOSHARD_ACTION_DIR")),
    ("INPUT_COMMAND", "plan"),
    ("GITHUB_RUN_ATTEMPT", "1"),
    ("GITHUB_SHA", "d4f8ba57"),
    ("GITHUB_EVENT_NAME", "push"),
    ("INPUT_GITHUB-TOKEN", "run-token"),
];

/// The variables that name the runner's files, and the files they name.
const RUNNER_FILES: [(&str, &str); 4] = [
    ("RUNNER_TEMP", "temp"),
    ("GITHUB_OUTPUT", "output"),
    ("GITHUB_STEP_SUMMARY", "summary"),
    ("GITHUB_PATH", "path"),
];

/// A workspace that is written to disk.
pub(crate) struct PlanCase {
    /// Holds the checkout and the runner's files.
    pub(crate) dir: tempfile::TempDir,
    /// Tells this case from the others of the process; it appears in every
    /// package name, team and owner.
    pub(crate) id: usize,
}

struct NoSetups;

impl CapabilityReadiness for NoSetups {
    fn wait_for_capabilities(
        &self,
        _: &BTreeSet<turboshard_plan::CapName>,
    ) -> ExportsFuture {
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

struct UnwritableWriter;

impl Write for UnwritableWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("refused"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::other("refused"))
    }
}

impl PlanCase {
    /// Writes the workspace under a new temporary directory and commits it.
    pub(crate) fn open(workspace: &PlanWorkspace) -> Self {
        let id = MockGithub::open_case().0;
        let dir = tempfile::tempdir().expect("make the case directory");
        let case = Self { dir, id };
        fs::create_dir_all(case.checkout_root()).expect("make the checkout");
        workspace.write_into(&case.checkout_root(), id);
        case
    }

    pub(crate) fn checkout_root(&self) -> PathBuf {
        self.dir.path().join("repo")
    }

    pub(crate) fn owner_name(&self) -> String {
        format!("case{}", self.id)
    }

    /// Replaces a file of the checkout and commits the change.
    pub(crate) fn write(&self, relative: &str, text: &str) {
        let path = self.checkout_root().join(relative);
        fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
        fs::write(path, text).expect("write the file");
        commit_all(&self.checkout_root()).expect("commit the change");
    }

    /// Replaces the config with the shared one followed by `extra`.
    pub(crate) fn write_config(&self, extra: &str) {
        let config = format!("{}{extra}", super::workspace::CONFIG);
        self.write(".github/turboshard.yml", &config);
    }

    /// Writes a file in the runner's temp directory and gives its path.
    pub(crate) fn write_temp(&self, name: &str, text: &str) -> PathBuf {
        let temp = self.dir.path().join("temp");
        fs::create_dir_all(&temp).expect("make the temp directory");
        fs::write(temp.join(name), text).expect("write the temp file");
        temp.join(name)
    }

    /// Gives the environment of a GitHub step that plans with `setup`.
    fn environment(&self, setup: &PlanSetup) -> ProcessEnvironment {
        let owner = self.owner_name();
        let own = [
            ("GITHUB_RUN_ID", setup.run.to_string()),
            ("GITHUB_REPOSITORY", format!("{owner}/repo")),
            (
                "GITHUB_WORKSPACE",
                self.checkout_root().display().to_string(),
            ),
            ("GITHUB_API_URL", MockGithub::base_url()),
            (
                "GITHUB_WORKFLOW_REF",
                format!(
                    "{owner}/repo/.github/workflows/ci.yml@refs/heads/main"
                ),
            ),
        ];
        let own = own.map(|(name, value)| (name.to_owned(), value));
        let files = RUNNER_FILES.map(|(name, file)| {
            let path = self.dir.path().join(file);
            (name.to_owned(), path.display().to_string())
        });
        let fixed = FIXED_VARIABLES.map(|(n, v)| (n.to_owned(), v.to_owned()));
        let caches = setup.caches.read_variables(MockGithub(self.id));
        let pairs = own.into_iter().chain(files).chain(fixed).chain(caches);
        let pairs = pairs.chain(setup.vars.iter().cloned());
        ProcessEnvironment::from_pairs(hosted_step_variables(pairs))
            .expect("build the environment")
    }

    /// Plans with `setup`, reading what the plan wrote.
    pub(crate) fn plan(&self, setup: &PlanSetup) -> PlanOutcome {
        self.attempt_plan(setup).expect("the plan succeeds")
    }

    /// Plans with `setup` and gives the plan's own failure when it fails.
    pub(crate) fn attempt_plan(
        &self,
        setup: &PlanSetup,
    ) -> Result<PlanOutcome, PlanFailure> {
        let environment = self.environment(setup);
        let inputs: PlanInputs =
            environment.inputs.parse_into().expect("parse the inputs");
        let mut protocol =
            RunnerProtocol::new(Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut log = Vec::new();
        let (planned, annotations, trace) = capture_trace(|| {
            let planned =
                inputs.run_plan(&environment, &mut protocol, &mut log);
            run_case_on_runtime(planned).expect("run the plan")
        });
        planned
            .map_err(|report| PlanFailure {
                report,
                annotations,
            })
            .map(|()| PlanOutcome {
                id: self.id,
                outputs: String::from_utf8_lossy(&protocol.outputs)
                    .parse::<EntryFile>()
                    .expect("parse the outputs")
                    .latest_values(NameComparison::IgnoreCase),
                summary: String::from_utf8_lossy(&protocol.summary)
                    .into_owned(),
                log: String::from_utf8_lossy(&log).into_owned(),
                phases: trace,
                file: self.read_stored_plan(&environment),
            })
    }

    /// Plans with the runner's files refusing every write.
    pub(crate) fn plan_unwritable(&self, setup: &PlanSetup) -> PlanFailure {
        let environment = self.environment(setup);
        let inputs: PlanInputs =
            environment.inputs.parse_into().expect("parse the inputs");
        let writer = || UnwritableWriter;
        let mut protocol =
            RunnerProtocol::new(writer(), writer(), writer(), writer());
        let mut log = writer();
        let (planned, annotations, _) = capture_trace(|| {
            let planned =
                inputs.run_plan(&environment, &mut protocol, &mut log);
            run_case_on_runtime(planned).expect("run the plan")
        });
        let report = planned.expect_err("the plan fails");
        PlanFailure {
            report,
            annotations,
        }
    }

    /// Runs every entry in its own clone of the checkout, and each must pass.
    pub(crate) fn run_shards(&self, entries: &[MatrixEntry]) {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        let settings: TurboSettings = MockGithub(self.id)
            .turbo_team_values()
            .into_iter()
            .collect();
        for entry in entries {
            let clone = tempfile::tempdir().expect("a clone directory");
            let target = clone.path().join("clone");
            clone_repository(&self.checkout_root(), &target).expect("clone");
            let root = AbsoluteSystemPathBuf::try_from(target.as_path())
                .expect("an absolute path");
            let options = ShardOptions {
                settings: settings.clone(),
                environment: BTreeMap::from([(
                    EnvVar::from("PATH"),
                    String::from(env!("PATH")),
                )]),
                ..ShardOptions::default()
            };
            let signals = runtime
                .block_on(async { ShardSignals::listen_for_signals() })
                .expect("listen for signals");
            let run =
                ShardTurboRun::new(root, entry, Arc::new(NoSetups), options);
            let ran = runtime
                .block_on(Box::pin(run.execute_tasks(&signals)))
                .expect("run the shard");
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
    }

    /// Stores `value` as the plan of run `id`, first attempt.
    pub(crate) fn store_plan<Plan: Serialize + Sync>(
        &self,
        id: u64,
        value: &Plan,
    ) {
        run_case_on_runtime(async {
            let cache = self.stored_cache();
            cache
                .put_plan(&self.stored_key(id), value)
                .await
                .expect("put");
            cache.finish_uploads().await.expect("finish");
        })
        .expect("a runtime");
    }

    /// Stores `traces` as the carried bundle of run `id`, first attempt.
    pub(crate) fn store_traces(&self, id: u64, traces: &[Trace]) {
        let key = self.stored_key(id);
        run_case_on_runtime(async {
            let cache = PlanCache::Turbo(self.stored_cache());
            let store = TraceStore::new(cache.clone(), key.repository.clone());
            store
                .carry_traces(
                    (key.run, key.attempt),
                    traces
                        .iter()
                        .map(|trace| {
                            StoredTrace::store_trace(trace).expect("store")
                        })
                        .collect(),
                )
                .await
                .expect("carry the traces");
            cache.finish_uploads().await.expect("finish");
        })
        .expect("a runtime");
    }

    /// Runs `work` with a cache that has already shut down and the case's
    /// environment, and gives what it returned and what it logged.
    pub(crate) fn run_with_closed_cache<Work, Done>(
        &self,
        work: impl FnOnce(PlanCache, ProcessEnvironment) -> Work,
    ) -> (Done, String)
    where
        Work: Future<Output = Done>,
    {
        let environment = self.environment(&PlanSetup::for_run(1));
        let (done, _, logged) = capture_trace(|| {
            run_case_on_runtime(async {
                let cache = self.stored_cache();
                cache.finish_uploads().await.expect("finish");
                work(PlanCache::Turbo(cache), environment).await
            })
            .expect("a runtime")
        });
        (done, logged)
    }

    /// Reads the traces that the plan job of run `id` carried forward.
    pub(crate) fn read_carried_traces(&self, id: u64) -> Vec<Trace> {
        let run = self.stored_key(id);
        let key = BundleKey {
            repository: run.repository,
            run: run.run,
            attempt: run.attempt,
            shard: ShardName::from("(carried)"),
            part: BundlePart::default(),
        };
        let bundle = run_case_on_runtime(async {
            let cache = PlanCache::Turbo(self.stored_cache());
            cache.read_bundle(&key).await.expect("read the bundle")
        })
        .expect("a runtime");
        bundle
            .map(|bundle| bundle.traces)
            .unwrap_or_default()
            .iter()
            .map(|trace| trace.decode_stored().expect("a trace"))
            .collect()
    }

    /// Reads the plan that the run attempt of `environment` stored, or null
    /// when it stored none.
    fn read_stored_plan(&self, environment: &ProcessEnvironment) -> Value {
        let run = &environment.guaranteed;
        let key = RunKey {
            attempt: run.run_attempt,
            ..self.stored_key(run.run_id.0)
        };
        let stored = run_case_on_runtime(async {
            let cache = self.stored_cache();
            cache.read_plan(&key).await.expect("read")
        })
        .expect("a runtime");
        stored.unwrap_or(Value::Null)
    }

    /// Stores a plan in the cache at `api`, which has already shut down when
    /// `closed` is set, and gives the error text of a failed store.
    pub(crate) fn store_plan_failure(
        &self,
        api: String,
        closed: bool,
    ) -> Option<String> {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        let _entered = runtime.enter();
        let cache = self.connect_cache_at(api);
        if closed {
            runtime.block_on(cache.finish_uploads()).expect("finish");
        }
        let key = self.stored_key(1);
        let plans = PlanCache::Turbo(cache);
        let stored = store_plan_in_cache(
            &plans,
            PlanStore::Turbo,
            &key,
            &"plan",
            async {},
        );
        let failed = runtime.block_on(stored).err();
        failed.map(|error| format!("{error:#}"))
    }

    pub(crate) fn stored_key(&self, id: u64) -> RunKey {
        RunKey {
            repository: format!("{}/repo", self.owner_name()),
            run: RunId(id),
            attempt: RunAttempt(1),
            step: build_hosted_plan_step(),
        }
    }

    /// Opens a cache on the case's team; it needs an async runtime.
    fn stored_cache(&self) -> RemoteCache {
        self.connect_cache_at(CacheMock::shared_instance().api_url())
    }

    /// Opens the cache at `api` on the case's team.
    fn connect_cache_at(&self, api: String) -> RemoteCache {
        let pairs = MockGithub(self.id)
            .turbo_team_values()
            .into_iter()
            .chain([("TURBO_API".to_owned(), api)]);
        let staging = self.dir.path().join("stored");
        fs::create_dir_all(&staging).expect("make the staging directory");
        let settings = pairs.collect::<TurboSettings>();
        RemoteCache::connect_remote_cache(&settings, staging).expect("connect")
    }
}

/// Runs `work` and gives what it logged at the default warn level, with the
/// error annotations in it as the run page receives them.
fn capture_trace<T>(
    work: impl FnOnce() -> T,
) -> (T, Vec<RunAnnotation>, String) {
    let seen = CaptureBuffer::default();
    let subscriber = LoggingSetup::with_level(LevelFilter::WARN)
        .build_subscriber(seen.clone());
    let done = tracing::subscriber::with_default(subscriber, work);
    let trace = seen.written_text();
    let annotations = trace.lines().filter_map(read_error_command).collect();
    (done, annotations, trace)
}

/// Reads the position properties of an `::error` workflow command line.
fn read_error_command(line: &str) -> Option<RunAnnotation> {
    let header = line.strip_prefix("::error ")?.split("::").next()?;
    let props: Vec<(&str, &str)> = header
        .split(',')
        .filter_map(|p| p.split_once('='))
        .collect();
    let find = |key: &str| {
        props.iter().find(|(name, _)| *name == key).map(|(_, v)| *v)
    };
    let number = |key: &str| find(key).and_then(|value| value.parse().ok());
    Some(RunAnnotation {
        file: find("file").map(str::to_owned),
        line: number("line").map(SourceLine),
        col: number("col").map(SourceColumn),
        ..RunAnnotation::new(String::new())
    })
}
