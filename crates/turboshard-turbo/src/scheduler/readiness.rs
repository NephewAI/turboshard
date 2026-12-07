//! The types that let a shard's setups tell the scheduler when capabilities are
//! ready and what they exported.

use std::{
    collections::{BTreeMap, BTreeSet},
    future::Future,
    path::PathBuf,
    pin::Pin,
};

use turboshard_plan::{CapName, EnvVar};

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
}
