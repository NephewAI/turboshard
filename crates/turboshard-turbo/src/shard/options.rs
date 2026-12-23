//! The options of a shard run that are not part of its matrix entry.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

use turborepo_run::EnvironmentVariableMap;
use turboshard_plan::{BatchRules, CacheForce, CapName, EnvVar, TaskRam};

use crate::scheduler::TaskFailureListener;
use crate::settings::TurboSettings;
use crate::trace::ShardTracing;

/// # Shard Run Options
///
/// What a shard run needs beyond its matrix entry: the force flag, the turbo
/// settings, the environment that turbo and its tasks start with, and the
/// setups that turbo waits for.
#[derive(Clone, Default, derive_more::Debug)]
pub struct ShardOptions {
    /// Whether the plan was forced, which adds `--force` to turbo's run.
    pub force: CacheForce,
    /// The `TURBO_*` values that turbo's config resolves its remote cache from.
    pub settings: TurboSettings,
    /// The environment that turbo's run and its tasks start with, which the
    /// exports of the `before-tasks` setups extend. The process's own
    /// environment is never read or changed. Empty means no variable at all.
    #[debug(skip)]
    pub environment: BTreeMap<EnvVar, String>,
    /// The setup capabilities that turbo needs before it starts any task; its
    /// run waits for them, and their exports reach turbo and every task. Empty
    /// means the run starts at once.
    pub before_tasks: BTreeSet<CapName>,
    /// Hears of the first failed task. When set, the run stops at that failure:
    /// no further task starts and the running ones are stopped. `None` means
    /// every task that can run does run.
    #[debug(skip)]
    pub failure_listener: Option<Arc<dyn TaskFailureListener>>,
    /// The config's batch rules, which make some tasks run together in one
    /// tool invocation. Empty means no task does.
    pub batch_rules: BatchRules,
    /// The memory that each task needs, from the config's `task-ram`; `None`
    /// means no task waits for memory.
    pub task_ram: Option<TaskRam>,
    /// The directory under which batches keep their working files.
    pub scratch_dir: PathBuf,
    /// What to trace, when the run records the files its tasks read; `None`
    /// means it records nothing.
    pub tracing: Option<ShardTracing>,
}

impl ShardOptions {
    /// Returns the environment of turbo's run: the options' environment, with
    /// `exported` variables set over it.
    pub(super) fn extend_environment(
        &self,
        exported: impl IntoIterator<Item = (String, String)>,
    ) -> EnvironmentVariableMap {
        let own = self
            .environment
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()));
        let mut all = EnvironmentVariableMap::default();
        all.extend(own.chain(exported));
        all
    }
}
