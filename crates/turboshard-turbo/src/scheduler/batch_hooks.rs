//! Implements turbo's batching hooks for the shard scheduler, which hand the
//! pools and the broker what the engine tells them.

use std::task::{Context, Poll};

use turborepo_engine::{BatchHooks, Scheduler};
use turborepo_process::Command;
use turborepo_task_id::TaskId;
use turboshard_plan::TaskKey;

use super::shard::ShardScheduler;

impl BatchHooks for ShardScheduler {
    fn wrap_command(&self, task: &TaskId<'_>, command: &mut Command) {
        let key = TaskKey::from(task);
        self.batching.get().into_iter().for_each(|broker| {
            broker.connect_member(&key, Scheduler::env(self, task), command);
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

    fn poll_held(&self, free_slots: usize, cx: &mut Context<'_>) -> Poll<()> {
        self.batching.get().map_or(Poll::Pending, |broker| {
            broker.pools.poll_held(free_slots, cx)
        })
    }
}
