//! The types that let a shard's setups tell the scheduler when capabilities are
//! ready and what they exported.

use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    path::PathBuf,
    pin::Pin,
};

use turboshard_plan::{CapName, EnvVar, TaskEnd, TaskKey};

/// # Setup Exports
///
/// The environment and `PATH` changes that a shard's setups exported to the
/// tasks that need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupExports {
    /// The variables that the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, String>,
    /// The directories that the setups wrote to `GITHUB_PATH`, in the order
    /// they were written.
    pub path: Vec<PathBuf>,
}

impl SetupExports {
    /// Returns these exports with `later` added: its variables win, and its
    /// directories follow the ones already here.
    pub(crate) fn to_overlaid_with(&self, later: &Self) -> Self {
        let env = self.env.iter().chain(&later.env);
        let new_dirs = later.path.iter().filter(|dir| !self.path.contains(dir));
        Self {
            env: env
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
            path: self.path.iter().chain(new_dirs).cloned().collect(),
        }
    }
}

/// # Capability Setup Error
///
/// A capability's setup failed, so the tasks that need it fail without
/// starting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct CapabilitySetupError {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// The reason the setup failed.
    pub reason: String,
}

/// # Exports Future
///
/// A future that resolves with the exports once all of a task's capabilities
/// are set up, or with the first setup failure.
pub type ExportsFuture = Pin<
    Box<dyn Future<Output = Result<SetupExports, CapabilitySetupError>> + Send>,
>;

/// # Capability Readiness
///
/// Says when capabilities are ready. The setups implement it and the scheduler
/// waits on it.
pub trait CapabilityReadiness: Send + Sync {
    /// Returns a future that resolves once every capability in `needs` is
    /// ready, with their exports.
    fn wait_for_capabilities(&self, needs: &BTreeSet<CapName>)
    -> ExportsFuture;

    /// Hears that `task` ended, so that a setup held back by a `before:` tag
    /// on it may start. A readiness with no such setup ignores it.
    fn note_task_end(&self, _task: &TaskKey, _end: TaskEnd) {}
}

/// # Failure Future
///
/// A future that resolves once a [`TaskFailureListener`] has handled a failure.
pub type FailureFuture = Pin<Box<dyn Future<Output = ()> + Send>>;

/// # Task Failure Listener
///
/// Hears of the first failed task of a shard run. When a shard's options carry
/// one, turbo starts no further task after that failure and stops the running
/// ones.
pub trait TaskFailureListener: Send + Sync {
    /// Handles the failure of `task`; turbo waits for the returned future
    /// before it counts the task as finished.
    fn handle_task_failure(&self, task: &TaskKey) -> FailureFuture;
}
