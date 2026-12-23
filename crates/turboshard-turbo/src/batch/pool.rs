//! The pools that hold the ready members of a batch definition back until
//! their batch may start.
//!
//! A member's gate waits in its pool instead of the member taking a slot. The
//! engine polls the pools while it has free slots, and the pool decides by
//! [`decision`] whether its batch starts.

mod decision;
mod dependents;
mod ledger;
mod release;
mod waiting;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};

use futures::task::AtomicWaker;
use tokio::sync::oneshot;
use turboshard_plan::TaskKey;

pub(crate) use self::dependents::TaskDependents;
use self::ledger::PoolLedger;
use self::waiting::{Pool, Waiter};
use super::discovery::BatchMember;

/// Takes a task when the runner has room for it, and tells whether it did.
pub(crate) type TaskAdmission<'a> = dyn Fn(&TaskKey) -> bool + 'a;

/// # Batch Pools
///
/// Holds the ready members of each batch definition in a pool until their
/// batch may start: when the pool is full, when no other member can still
/// become ready in the shard, or when a slot would idle.
pub(crate) struct BatchPools {
    /// What the pools know.
    state: Mutex<PoolLedger>,
    /// Wakes the engine when the pools changed.
    waker: AtomicWaker,
}

impl BatchPools {
    /// Makes the pools of `members`, whose dependents are `dependents`.
    pub(crate) fn new(
        members: &BTreeMap<TaskKey, BatchMember>,
        dependents: TaskDependents,
    ) -> Self {
        let definitions = members
            .iter()
            .map(|(task, member)| (task.clone(), member.definition.clone()));
        Self {
            state: Mutex::new(PoolLedger {
                members: definitions.collect(),
                dependents,
                pools: BTreeMap::new(),
                arrived: BTreeSet::new(),
                failed: BTreeSet::new(),
                released: BTreeMap::new(),
                next_batch: 0,
            }),
            waker: AtomicWaker::new(),
        }
    }

    /// Locks the state.
    fn lock_state(&self) -> MutexGuard<'_, PoolLedger> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Returns whether `task` runs in batches.
    pub(crate) fn is_member(&self, task: &TaskKey) -> bool {
        self.lock_state().members.contains_key(task)
    }

    /// Puts the member `task` in its pool and returns what resolves when its
    /// batch starts; `None` when `task` is no member. A lower `priority`
    /// starts first.
    pub(crate) fn join_pool(
        &self,
        task: &TaskKey,
        priority: f64,
    ) -> Option<oneshot::Receiver<()>> {
        let (open, wait) = oneshot::channel();
        let mut state = self.lock_state();
        let definition = state.members.get(task).cloned()?;
        state.arrived.insert(task.clone());
        let held = Vec::new();
        let pool = state.pools.entry(task.task.clone());
        let pool = pool.or_insert_with(|| Pool { definition, held });
        let task = task.clone();
        pool.held.push(Waiter {
            task,
            priority,
            open,
        });
        drop(state);
        self.waker.wake();
        Some(wait)
    }

    /// Notes that `task` failed, so the members that wait on it never join.
    pub(crate) fn note_failed(&self, task: &TaskKey) {
        self.lock_state().failed.insert(task.clone());
        self.waker.wake();
    }

    /// Starts the batches that are due given `free_slots` that no ready task
    /// can use, each once `admits` takes its first member, and is ready when
    /// any started. Wakes `cx` when a member joins or a task fails.
    pub(crate) fn poll_held(
        &self,
        free_slots: usize,
        admits: &TaskAdmission<'_>,
        cx: &mut Context<'_>,
    ) -> Poll<()> {
        self.waker.register(cx.waker());
        if self.lock_state().release_due(free_slots, admits) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }

    /// Picks the tasks of `ready` that start in one slot with `picked`, which
    /// are those released in the same batch, as indices into `ready`.
    pub(crate) fn take_batch_mates(
        &self,
        picked: &TaskKey,
        ready: &[TaskKey],
    ) -> Vec<usize> {
        let mut state = self.lock_state();
        let number = state.released.remove(picked);
        let mates: Vec<usize> = ready
            .iter()
            .enumerate()
            .filter(|(_, task)| {
                number.is_some() && state.released.get(*task) == number.as_ref()
            })
            .map(|(index, _)| index)
            .collect();
        mates
            .iter()
            .filter_map(|index| ready.get(*index))
            .for_each(|task| {
                state.released.remove(task);
            });
        mates
    }
}

#[cfg(test)]
mod pool_tests;
