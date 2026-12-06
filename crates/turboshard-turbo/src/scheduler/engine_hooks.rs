//! The engine's scheduler hooks, implemented for the shard scheduler.

use std::env::{join_paths, split_paths};

use turborepo_engine::{Gate, GateFailure, Scheduler};
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::shard_scheduler::ShardScheduler;
use crate::readiness::SetupExports;

impl ShardScheduler {
    /// The `PATH` with the exported directories first, when any were.
    fn render_path_entry(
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
}

impl Scheduler for ShardScheduler {
    fn priority(&self, task: &TaskId<'_>) -> f64 {
        self.task_seconds(&TaskKey::from(task))
    }

    fn env(&self, task: &TaskId<'_>) -> Vec<(String, String)> {
        let key = TaskKey::from(task);
        let exports = self.exports.get_exports(&key);
        let shard = self.shard_env.iter();
        let overlay = self
            .planned
            .get(&key)
            .into_iter()
            .flat_map(|planned| &planned.env);
        let given = exports
            .env
            .iter()
            .map(|(name, value)| (name, value.clone()));
        shard
            .map(|(name, value)| (name, value.to_string()))
            .chain(given)
            .chain(overlay.map(|(name, value)| (name, value.to_string())))
            .map(|(name, value)| (name.to_string(), value))
            .chain(self.render_path_entry(&exports))
            .collect()
    }

    fn gate(&self, task: &TaskId<'_>) -> Gate {
        let key = TaskKey::from(task);
        let wanted = self.needs.get().map(|needs| needs.get_needs(&key));
        let Some(wanted) = wanted.filter(|wanted| !wanted.is_empty()) else {
            return Gate::Open;
        };
        let waiting = self.readiness.wait_for_capabilities(&wanted);
        let exports = self.exports.clone();
        Gate::Wait(Box::pin(async move {
            let ready = waiting
                .await
                .map_err(|failed| GateFailure(failed.to_string()))?;
            exports.insert_exports(key, ready);
            Ok(())
        }))
    }
}
