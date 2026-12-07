//! How a shard's setups tell its tasks when they are ready.

use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    path::PathBuf,
    pin::Pin,
};

use turboshard_plan::{CapName, EnvVar};

/// What a shard's setups exported to the tasks that need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupExports {
    /// Variables the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, String>,
    /// Directories the setups wrote to `GITHUB_PATH`, first written first.
    pub path: Vec<PathBuf>,
}

/// A capability's setup failed, so the tasks that need it fail unstarted.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("setup `{capability}` failed: {reason}")]
pub struct CapabilitySetupError {
    /// The capability whose setup failed.
    pub capability: CapName,
    /// What went wrong.
    pub reason: String,
}

/// Resolves once a task's capabilities are set up.
pub type ExportsFuture = Pin<
    Box<dyn Future<Output = Result<SetupExports, CapabilitySetupError>> + Send>,
>;

/// Says when capabilities are ready: setups implement it, the scheduler waits.
pub trait CapabilityReadiness: Send + Sync {
    /// Resolves once every capability in `needs` is ready, with their exports.
    fn wait_for_capabilities(&self, needs: &BTreeSet<CapName>)
    -> ExportsFuture;
}
