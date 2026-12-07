//! What a shard's setups exported to the tasks that need them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use turboshard_plan::EnvVar;

/// What a shard's setups exported to the tasks that need them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetupExports {
    /// Variables the setups wrote to `GITHUB_ENV`.
    pub env: BTreeMap<EnvVar, String>,
    /// Directories the setups wrote to `GITHUB_PATH`, first written first.
    pub path: Vec<PathBuf>,
}

impl SetupExports {
    /// Adds what a later writer left over this one's.
    pub(crate) fn overlay_later(&mut self, later: &Self) {
        self.env.extend(later.env.clone());
        self.path.extend(later.path.iter().cloned());
    }
}
