//! Implements turbo's engine scheduler hooks for the shard scheduler: priority,
//! task environment and the setup gate.

use std::env::{join_paths, split_paths};

use turborepo_engine::{FailureFuture, Gate, GateFailure, Scheduler};
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::shard::ShardScheduler;
use crate::scheduler::SetupExports;

impl ShardScheduler {
    /// Renders the `PATH` entry with the exported directories first, or `None`
    /// when the setups exported none.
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

impl Scheduler for ShardScheduler {
    fn priority(&self, task: &TaskId<'_>) -> f64 {
        self.task_priority(&TaskKey::from(task))
    }

    fn env(&self, task: &TaskId<'_>) -> Vec<(String, String)> {
        let key = TaskKey::from(task);
        let exports = self
            .before
            .to_overlaid_with(&self.exports.get_exports(&key));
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

    fn task_failed(&self, task: &TaskId<'_>) -> FailureFuture {
        self.failure_listener.as_ref().map_or_else(
            || -> FailureFuture { Box::pin(std::future::ready(())) },
            |listener| listener.handle_task_failure(&TaskKey::from(task)),
        )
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
