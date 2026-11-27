//! How a shard's setups tell its tasks when they are ready.

use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    path::PathBuf,
    pin::Pin,
};

use turboshard_plan::{CapName, EnvVar};

text_type!(
    /// An environment variable's value, as a setup exported it.
    EnvValue
);

text_type!(
    /// Why a setup failed, in a line.
    SetupReason
);

/// What a shard's setups exported to the tasks that need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Exports {
    /// Variables the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, EnvValue>,
    /// Directories the setups wrote to `GITHUB_PATH`, first written first.
    pub path: Vec<PathBuf>,
}

/// A setup that failed, so the tasks that need it fail without starting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct SetupFailed {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// What went wrong.
    pub reason: SetupReason,
}

/// Resolves once a task's capabilities are set up.
pub type Waiting =
    Pin<Box<dyn Future<Output = Result<Exports, SetupFailed>> + Send>>;

/// Says when capabilities are ready: setups implement it, the scheduler waits.
pub trait Readiness: Send + Sync {
    /// Resolves once every capability in `needs` is ready, with their exports.
    fn wait(&self, needs: &BTreeSet<CapName>) -> Waiting;
}
