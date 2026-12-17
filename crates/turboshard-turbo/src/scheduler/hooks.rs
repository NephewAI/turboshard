//! Implements turbo's engine scheduler hooks for the shard scheduler: priority,
//! task environment, batching and the setup gate.

use turborepo_engine::{FailureFuture, Gate, GateFailure, Scheduler};
use turborepo_process::Command;
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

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

    fn task_failed(&self, task: &TaskId<'_>) -> FailureFuture {
        self.failure_listener.as_ref().map_or_else(
            || -> FailureFuture { Box::pin(std::future::ready(())) },
            |listener| listener.handle_task_failure(&TaskKey::from(task)),
        )
    }

    fn wrap_command(&self, task: &TaskId<'_>, command: &mut Command) {
        let key = TaskKey::from(task);
        self.batching.get().into_iter().for_each(|broker| {
            broker.connect_member(&key, self.env(task), command);
        });
    }

    fn batch_mates(
        &self,
        picked: &TaskId<'_>,
        ready: &[TaskId<'static>],
    ) -> Vec<usize> {
        let keys: Vec<TaskKey> = ready.iter().map(TaskKey::from).collect();
        let found = self
            .batching
            .get()
            .map(|broker| broker.group_ready(&TaskKey::from(picked), &keys));
        found.unwrap_or_default()
    }

    fn batch_member_finished(&self, task: &TaskId<'_>) {
        let key = TaskKey::from(task);
        self.batching
            .get()
            .into_iter()
            .for_each(|broker| broker.release_member(&key));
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
