//! Builds the matrix entries that tests run and runs them as shards in clones
//! of a written workspace.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{
    CapName, CpuCount, JobGroup, MatrixEntry, MatrixTask, PackageName,
    PoolName, Rendered, RenderedRunsOn, RunnerRam, ScriptPresence, ShardIndex,
    ShardName, TaskConcurrency, TaskHash, TaskKey, TaskPromotion, TaskWorkers,
};

use super::git_clone::GitClone;
use super::written_workspace::WrittenWorkspace;
use crate::TurboError;
use crate::graph::{LoadedGraph, TaskGraph};
use crate::scheduler::{
    CapabilityReadiness, CapabilitySetupError, ExportsFuture, SetupExports,
};
use crate::shard::{ShardOptions, ShardOutcome, ShardSignals, ShardTurboRun};

/// A shard with no setups, where every capability is ready at once.
pub(crate) struct NoSetups;

impl CapabilityReadiness for NoSetups {
    fn wait_for_capabilities(
        &self,
        _needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

/// A readiness where waiting for any capability ends with these exports or this
/// failure, and waiting for none ends at once with no exports.
pub(crate) struct ScriptedSetups(
    pub(crate) Result<SetupExports, CapabilitySetupError>,
);

impl CapabilityReadiness for ScriptedSetups {
    fn wait_for_capabilities(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        let ended = if needs.is_empty() {
            Ok(SetupExports::default())
        } else {
            self.0.clone()
        };
        Box::pin(async { ended })
    }
}

/// A readiness that records the needs of every wait that names a capability.
#[derive(Default)]
pub(crate) struct RecordingSetups {
    /// The needs of each wait, as a set of distinct capability sets.
    asked: Mutex<BTreeSet<BTreeSet<CapName>>>,
}

impl RecordingSetups {
    /// Collects the distinct needs asked so far.
    pub(crate) fn collect_asked_needs(&self) -> BTreeSet<BTreeSet<CapName>> {
        self.asked.lock().expect("an unpoisoned lock").clone()
    }
}

impl CapabilityReadiness for RecordingSetups {
    fn wait_for_capabilities(
        &self,
        needs: &BTreeSet<CapName>,
    ) -> ExportsFuture {
        let mut asked = self.asked.lock().expect("an unpoisoned lock");
        if !needs.is_empty() {
            asked.insert(needs.clone());
        }
        drop(asked);
        Box::pin(async { Ok(SetupExports::default()) })
    }
}

/// Builds a shard entry for `tasks`, with the hashes that `graph` holds for
/// them.
pub(crate) fn build_hashed_entry(
    graph: &TaskGraph,
    tasks: &[TaskKey],
    index: u16,
) -> MatrixEntry {
    let dependencies = list_outside_dependencies(graph, tasks);
    let tasks = tasks.iter().map(|key| build_matrix_task(graph, key));
    MatrixEntry {
        name: ShardName::from(format!("linux {index}/9 · test")),
        group: JobGroup::from("default"),
        index: ShardIndex(index),
        pool: PoolName::from("test"),
        runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
        cpus: CpuCount::default(),
        ram: RunnerRam(8),
        concurrency: TaskConcurrency::default(),
        workers: TaskWorkers(1),
        seconds: Duration::from_secs(1),
        needs: BTreeMap::new(),
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        sparse: String::new(),
        holds: BTreeMap::new(),
        tasks: tasks.collect(),
        dependencies,
    }
}

/// Builds the task of an entry with the hash and parts that `graph` holds.
fn build_matrix_task(graph: &TaskGraph, key: &TaskKey) -> MatrixTask {
    let task = graph.tasks.find_task(key);
    MatrixTask {
        id: key.clone(),
        rank: Duration::from_secs(1),
        promotion: TaskPromotion::default(),
        hash: task.and_then(|task| task.hash.clone()),
        parts: task.and_then(|task| task.parts.clone()),
        env: BTreeMap::new(),
    }
}

/// Lists the hash of each task that one of `keys` depends on and that is not
/// one of them.
fn list_outside_dependencies(
    graph: &TaskGraph,
    keys: &[TaskKey],
) -> BTreeMap<TaskKey, TaskHash> {
    let tasks = keys.iter().filter_map(|key| graph.tasks.find_task(key));
    tasks
        .flat_map(|task| task.deps.iter())
        .filter_map(|dep| graph.tasks.get(dep.0))
        .filter(|(key, _)| !keys.contains(key))
        .filter_map(|(key, task)| Some((key.clone(), task.hash.clone()?)))
        .collect()
}

/// Builds an entry that lists each task with its rank in seconds and no hash.
pub(crate) fn build_timed_entry(tasks: &[(TaskKey, u32)]) -> MatrixEntry {
    let mut entry = build_hashed_entry(&TaskGraph::default(), &[], 1);
    entry.tasks = tasks
        .iter()
        .map(|(key, seconds)| MatrixTask {
            id: key.clone(),
            rank: Duration::from_secs(u64::from(*seconds)),
            promotion: TaskPromotion::default(),
            hash: None,
            parts: None,
            env: BTreeMap::new(),
        })
        .collect();
    entry
}

/// Builds a signal handler that fires only when notified inside this process.
pub(crate) fn build_quiet_signals() -> ShardSignals {
    ShardSignals(turborepo_signals::SignalHandler::new(
        futures::stream::pending(),
    ))
}

/// Runs `entry` in `root` with no signals and with `readiness` as the setups.
pub(crate) async fn run_quietly(
    root: AbsoluteSystemPathBuf,
    entry: &MatrixEntry,
    readiness: Arc<dyn CapabilityReadiness>,
    options: ShardOptions,
) -> Result<ShardOutcome, TurboError> {
    let signals = build_quiet_signals();
    let run = ShardTurboRun::new(root, entry, readiness, options);
    Box::pin(run.execute_tasks(&signals)).await
}

impl TaskGraph {
    /// Collects the hashes of the tasks that have a script, which are the ones
    /// that run.
    pub(crate) fn collect_scripted_hashes(&self) -> Vec<TaskHash> {
        let scripted = self
            .tasks
            .iter()
            .map(|(_, task)| task)
            .filter(|task| task.script == ScriptPresence::Present);
        scripted.filter_map(|task| task.hash.clone()).collect()
    }
}

impl WrittenWorkspace {
    /// Loads the graph and builds one shard entry that lists every task of the
    /// workspace.
    pub(crate) async fn plan_all_tasks(&self) -> (LoadedGraph, MatrixEntry) {
        let loaded = self.load_shared_graph().await;
        let entry = build_hashed_entry(&loaded.graph, &self.list_tasks(), 1);
        (loaded, entry)
    }

    /// Builds one shard entry per package, each listing that package's tasks.
    pub(crate) fn plan_package_entries(
        &self,
        graph: &TaskGraph,
    ) -> Vec<MatrixEntry> {
        let by_package = self.list_tasks().into_iter().fold(
            BTreeMap::<PackageName, Vec<TaskKey>>::new(),
            |mut by_package, task| {
                by_package
                    .entry(task.package.clone())
                    .or_default()
                    .push(task);
                by_package
            },
        );
        by_package
            .values()
            .zip(1u16..)
            .map(|(tasks, index)| build_hashed_entry(graph, tasks, index))
            .collect()
    }

    /// Runs `entry` as a shard in a fresh clone of the workspace, with no
    /// setups.
    pub(crate) async fn run_in_clone(
        &self,
        entry: &MatrixEntry,
        signals: &ShardSignals,
    ) -> Result<ShardOutcome, TurboError> {
        let clone = GitClone::clone_repository(&self.root_dir());
        let run = ShardTurboRun::new(
            clone.turbo_root(),
            entry,
            Arc::new(NoSetups),
            self.shard_options(),
        );
        Box::pin(run.execute_tasks(signals)).await
    }
}
