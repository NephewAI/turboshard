//! What a shard's setups exported to the tasks that need them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use turboshard_plan::{CapName, EnvVar};

/// What a shard's setups exported to the tasks that need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupExports {
    /// Variables the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, String>,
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
    pub reason: String,
}
