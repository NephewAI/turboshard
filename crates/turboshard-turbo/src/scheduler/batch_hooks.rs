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
        let picked = TaskKey::from(picked);
        let broker = self.batching.get();
        let mates = broker
            .map(|broker| broker.group_ready(&picked, &keys))
            .unwrap_or_default();
        self.ram.iter().for_each(|ram| {
            let mut ledger = ram.lock_ledger();
            let mates = mates.iter().filter_map(|index| keys.get(*index));
            mates
                .chain([&picked])
                .for_each(|task| ledger.note_started(task));
        });
        mates
    }

    fn task_finished(&self, task: &TaskId<'_>) {
        let key = TaskKey::from(task);
        self.ram
            .iter()
            .for_each(|ram| ram.lock_ledger().note_finished(&key));
        self.batching
            .get()
            .into_iter()
            .for_each(|broker| broker.release_member(&key));
    }

    fn poll_held(&self, free_slots: usize, cx: &mut Context<'_>) -> Poll<()> {
        let ram = self.ram.as_ref();
        let count_idle = || {
            ram.map_or(free_slots, |ram| {
                ram.lock_ledger().count_idle(free_slots)
            })
        };
        let admits = |task: &TaskKey| {
            ram.is_none_or(|ram| ram.lock_ledger().admit_task(task))
        };
        let batches = self.batching.get().map_or(Poll::Pending, |broker| {
            broker.pools.poll_held(count_idle(), &admits, cx)
        });
        let tasks =
            ram.map_or(Poll::Pending, |ram| ram.poll_held(count_idle(), cx));
        if batches.is_ready() { batches } else { tasks }
    }
}
