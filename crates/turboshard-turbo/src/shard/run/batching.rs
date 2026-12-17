//! Opens the broker for the tasks of a shard that the config batches.

use turborepo_run::Run;

use super::ShardTurboRun;
use crate::batch::{BatchBroker, TaskDependents, discover_members};

impl ShardTurboRun<'_> {
    /// Opens the broker for the entry's batched tasks, if it has any.
    pub(super) fn open_batching(&self, run: &Run) -> Option<BatchBroker> {
        let root = self.root.as_std_path();
        let rules = &self.options.batch_rules;
        let members = discover_members(run, self.entry, rules, root);
        let base = self
            .options
            .environment
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()));
        BatchBroker::open_for(
            members,
            TaskDependents::read_from(run),
            root.to_path_buf(),
            &self.options.scratch_dir,
            base.collect(),
        )
    }
}
