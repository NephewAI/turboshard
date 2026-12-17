//! Implements turbo's engine scheduler hooks for the shard scheduler: priority,
//! task environment, failures and the gate.

use turborepo_engine::{BatchHooks, FailureFuture, Gate, Scheduler};
use turborepo_process::Command;
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::gating::wait_for_gates;
use super::shard::ShardScheduler;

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

    fn prepare_spawn(&self, task: &TaskId<'_>, command: &mut Command) {
        let key = TaskKey::from(task);
        let batched = self
            .batching
            .get()
            .is_some_and(|broker| broker.pools.is_member(&key));
        self.tracing
            .iter()
            .filter(|_| !batched)
            .for_each(|recorder| recorder.watch_task(&key, command));
    }

    fn command_exited(&self, task: &TaskId<'_>, succeeded: bool) {
        let key = TaskKey::from(task);
        self.tracing
            .iter()
            .for_each(|recorder| recorder.finish_task(&key, succeeded));
    }

    fn task_failed(&self, task: &TaskId<'_>) -> FailureFuture {
        self.batching.get().into_iter().for_each(|broker| {
            broker.pools.note_failed(&TaskKey::from(task));
        });
        self.failure_listener.as_ref().map_or_else(
            || -> FailureFuture { Box::pin(std::future::ready(())) },
            |listener| listener.handle_task_failure(&TaskKey::from(task)),
        )
    }

    fn gate(&self, task: &TaskId<'_>) -> Gate {
        let key = TaskKey::from(task);
        let setup = self.make_setup_gate(&key);
        let pools = self.batching.get().map(|broker| broker.pools.clone());
        let member = pools.as_ref().is_some_and(|pools| pools.is_member(&key));
        if setup.is_none() && !member {
            return Gate::Open;
        }
        let priority = self.task_priority(&key);
        Gate::Wait(Box::pin(wait_for_gates(key, setup, pools, priority)))
    }

    fn batching(&self) -> Option<&dyn BatchHooks> {
        self.batching.get().map(|_| -> &dyn BatchHooks { self })
    }
}
