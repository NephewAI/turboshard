//! The tasks that wait for a runner's memory and those that got some.

use std::collections::BTreeSet;

use tokio::sync::oneshot;
use turboshard_plan::TaskKey;

use super::ram_account::RamAccount;

/// A ready task that waits for memory.
#[derive(Debug)]
pub(crate) struct HeldTask {
    /// The task.
    pub(crate) task: TaskKey,
    /// The task's priority, lowest first.
    pub(crate) priority: f64,
    /// Opens the task's gate once it may start.
    pub(crate) open: oneshot::Sender<()>,
}

/// The memory of one runner and the tasks that wait for it.
#[derive(Debug)]
pub(crate) struct RamLedger {
    /// The memory that the admitted tasks hold.
    account: RamAccount,
    /// The tasks that wait.
    pub(crate) held: Vec<HeldTask>,
    /// The admitted tasks that no slot took yet.
    unstarted: BTreeSet<TaskKey>,
}

impl RamLedger {
    /// Starts with no task and the memory of `account`.
    pub(crate) const fn new(account: RamAccount) -> Self {
        Self {
            account,
            held: Vec::new(),
            unstarted: BTreeSet::new(),
        }
    }

    /// Gives `task` its memory when it fits, and tells whether it did.
    pub(crate) fn admit_task(&mut self, task: &TaskKey) -> bool {
        let fits = self.account.has_room_for(task);
        if fits {
            self.account.charge_task(task);
            self.unstarted.insert(task.clone());
        }
        fits
    }

    /// Returns how many of `free` slots are left once the admitted tasks took
    /// theirs.
    pub(crate) fn count_idle(&self, free: usize) -> usize {
        free.saturating_sub(self.unstarted.len())
    }

    /// Admits the best waiting task and opens its gate; `None` when there is no
    /// idle slot or the task does not fit yet. No other task passes it, or
    /// small tasks could keep a large one waiting for good.
    pub(crate) fn open_next(&mut self, idle: usize) -> Option<()> {
        let waiting = self.held.iter().enumerate().take_while(|_| idle > 0);
        let (at, _) = waiting
            .min_by(|(_, a), (_, b)| a.priority.total_cmp(&b.priority))
            .filter(|(_, held)| self.account.has_room_for(&held.task))?;
        let next = self.held.remove(at);
        self.admit_task(&next.task);
        next.open.send(()).ok()
    }

    /// Notes that a slot took `task`.
    pub(crate) fn note_started(&mut self, task: &TaskKey) {
        self.unstarted.remove(task);
    }

    /// Takes back the memory of `task`, which finished.
    pub(crate) fn note_finished(&mut self, task: &TaskKey) {
        self.unstarted.remove(task);
        self.account.release_task(task);
    }
}

#[cfg(test)]
mod ram_ledger_tests;
