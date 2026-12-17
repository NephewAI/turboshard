//! Opens the broker for the tasks of a shard that the config batches.

use turborepo_run::Run;

use super::ShardTurboRun;
use crate::batch::{BatchBroker, ScriptPath, TaskDependents, discover_members};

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
        let manager = run.pkg_dep_graph().package_manager();
        let script_path = ScriptPath::new(root.to_path_buf(), manager);
        BatchBroker::open_for(
            members,
            TaskDependents::read_from(run),
            script_path,
            &self.options.scratch_dir,
            base.collect(),
        )
    }
}
