//! The environment that the shard scheduler gives turbo's run and each task:
//! the exported variables and the `PATH` with the exported directories first.

use std::env::{join_paths, split_paths};

use super::shard::ShardScheduler;
use crate::scheduler::SetupExports;

impl ShardScheduler {
    /// Renders the `PATH` entry with the exported directories first, or `None`
    /// when the setups exported none.
    pub(super) fn render_path_entry(
        &self,
        exports: &SetupExports,
    ) -> Option<(String, String)> {
        let inherited = self.inherited_path.iter().flat_map(split_paths);
        let dirs = exports.path.iter().cloned().chain(inherited);
        let joined = join_paths(dirs).ok()?;
        let exported = !exports.path.is_empty();
        exported
            .then(|| ("PATH".to_owned(), joined.to_string_lossy().into_owned()))
    }

    /// Lists the variables that turbo's own run reads on top of the process
    /// environment: what the `before-tasks` setups exported, with `PATH`
    /// extended.
    pub(crate) fn render_run_environment(&self) -> Vec<(String, String)> {
        let env = self
            .before
            .env
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()));
        env.chain(self.render_path_entry(&self.before)).collect()
    }
}
