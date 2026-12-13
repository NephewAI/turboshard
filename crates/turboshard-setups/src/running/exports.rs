//! This module holds what a shard's setups exported to the tasks that need
//! them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use turboshard_plan::EnvVar;

use crate::protocol::EntryName;

/// # Setup Exports
///
/// What a shard's setups exported to the tasks that need them: environment
/// variables and `PATH` directories. A setup's own result also holds the
/// outputs of its steps.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupExports {
    /// The variables that the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, String>,
    /// The directories that the setups wrote to `GITHUB_PATH`, with the first
    /// written first.
    pub path: Vec<PathBuf>,
    /// The outputs that a setup's own top-level steps wrote, a later step
    /// winning. Tasks do not see them.
    pub outputs: BTreeMap<EntryName, String>,
}

impl SetupExports {
    /// Adds what a later writer left, which wins over what this value holds.
    pub(crate) fn overlay_later(&mut self, later: &Self) {
        self.env.extend(later.env.clone());
        self.path.extend(later.path.iter().cloned());
    }
}
