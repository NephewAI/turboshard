//! The scheduler of one shard run and its construction from a matrix entry.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use turboshard_plan::{
    CapFlag, CapName, EnvVar, MatrixEntry, MatrixTask, Rendered, RunnerRam,
    TaskKey, TaskRam,
};

use super::exports::ExportStore;
use super::needs::TaskNeeds;
use super::ram_gate::RamGate;
use crate::batch::BatchBroker;
use crate::scheduler::{
    CapabilityReadiness, SetupExports, TaskFailureListener,
};
use crate::trace::TraceRecorder;

/// # Shard Scheduler
///
/// The scheduler of one shard run. It orders ready tasks with the promoted
/// ones first and by rank within each group, holds them until their setups
/// finish, and adds environment variables.
#[derive(derive_more::Debug)]
pub struct ShardScheduler {
    /// The matrix entry's tasks, keyed by task id.
    pub(super) planned: BTreeMap<TaskKey, MatrixTask>,
    /// The environment variables that apply to every task of the shard.
    pub(super) shard_env: BTreeMap<EnvVar, Rendered>,
    /// The setup capabilities that the entry turns on.
    enabled: BTreeSet<CapName>,
    /// The seconds added to a promoted task's rank so that it outranks every
    /// regular task: more than the entry's largest rank.
    promotion_lift: f64,
    /// The memory of the runner.
    room: RunnerRam,
    /// What each task waits for, set once turbo's run is built and limited to
    /// the capabilities the entry enables.
    pub(super) needs: OnceLock<TaskNeeds>,
    /// The source that says when capabilities are ready.
    #[debug(skip)]
    pub(super) readiness: Arc<dyn CapabilityReadiness>,
    /// The store of what each task's setups exported.
    pub(super) exports: Arc<ExportStore>,
    /// The `PATH` value that the exported directories go in front of; `None`
    /// means no inherited path.
    pub(super) inherited_path: Option<String>,
    /// What the `before-tasks` setups exported, which every task and turbo's
    /// own run receive; empty when there are none.
    pub(super) before: SetupExports,
    /// Hears of the first failed task, if the run stops at it.
    #[debug(skip)]
    pub(super) failure_listener: Option<Arc<dyn TaskFailureListener>>,
    /// Runs the tasks that the config batches, set once turbo's run is built.
    #[debug(skip)]
    pub(super) batching: OnceLock<BatchBroker>,
    /// Holds the tasks back until their memory fits; `None` means no task waits
    /// for memory.
    pub(super) ram: Option<Arc<RamGate>>,
    /// Records the files each task reads; `None` means no task is traced.
    pub(super) tracing: Option<Arc<TraceRecorder>>,
}

impl ShardScheduler {
    /// # New Shard Scheduler
    ///
    /// Creates the scheduler for `entry`, with each task waiting on `readiness`
    /// and `inherited_path` as the base `PATH`.
    pub fn new(
        entry: &MatrixEntry,
        readiness: Arc<dyn CapabilityReadiness>,
        inherited_path: Option<String>,
    ) -> Self {
        let enabled = entry
            .needs
            .iter()
            .filter(|(_, flag)| **flag == CapFlag::On)
            .map(|(name, _)| name.clone())
            .collect();
        let planned = entry
            .tasks
            .iter()
            .map(|task| (task.id.clone(), task.clone()))
            .collect();
        let largest = entry.tasks.iter().map(|task| task.rank.as_secs_f64());
        Self {
            planned,
            shard_env: entry.env.clone(),
            enabled,
            promotion_lift: largest.fold(0.0, f64::max) + 1.0,
            room: entry.ram,
            needs: OnceLock::new(),
            readiness,
            exports: Arc::default(),
            inherited_path,
            before: SetupExports::default(),
            failure_listener: None,
            batching: OnceLock::new(),
            ram: None,
            tracing: None,
        }
    }

    /// # Before-Tasks Exports
    ///
    /// Gives every task, and the run's own environment, what the `before-tasks`
    /// setups exported.
    #[must_use]
    pub fn with_before_exports(mut self, before: SetupExports) -> Self {
        self.before = before;
        self
    }

    /// # Failure Listener
    ///
    /// Tells `listener` of each task whose command fails.
    #[must_use]
    pub fn with_failure_listener(
        mut self,
        listener: Option<Arc<dyn TaskFailureListener>>,
    ) -> Self {
        self.failure_listener = listener;
        self
    }

    /// # Task Memory
    ///
    /// Starts a task only when the memory that `needs` says it needs fits
    /// beside the running ones. `None` leaves the slots as the only limit.
    #[must_use]
    pub fn with_task_ram(mut self, needs: Option<TaskRam>) -> Self {
        let room = self.room;
        self.ram = needs.map(|needs| Arc::new(RamGate::new(needs, room)));
        self
    }

    /// # Set Task Needs
    ///
    /// Sets what each task waits for, once turbo's run is built. Only the first
    /// call takes effect.
    pub fn set_needs(&self, needs: &TaskNeeds) {
        self.needs.set(needs.restrict_to(&self.enabled)).ok();
    }

    /// Sets the broker that runs the batched tasks. Only the first call takes
    /// effect.
    pub(crate) fn set_batching(&self, broker: BatchBroker) {
        self.batching.set(broker).ok();
    }

    /// Returns the negated rank of a task in seconds, less the promotion lift
    /// when the task is promoted, which turbo starts lowest first; zero when
    /// the entry does not list the task.
    pub(super) fn task_priority(&self, key: &TaskKey) -> f64 {
        self.planned.get(key).map_or(0.0, |task| {
            let promoted = f64::from(u8::from(bool::from(task.promotion)));
            let lift = promoted * self.promotion_lift;
            -(task.rank.as_secs_f64() + lift)
        })
    }
}
