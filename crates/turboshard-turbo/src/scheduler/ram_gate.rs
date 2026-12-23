//! The gate that holds ready tasks back until their memory fits on the runner.

mod ram_account;
mod ram_ledger;

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll};

use futures::task::AtomicWaker;
use tokio::sync::oneshot;
use turboshard_plan::{RunnerRam, TaskKey, TaskRam};

use self::ram_account::RamAccount;
use self::ram_ledger::{HeldTask, RamLedger};

/// # Memory Gate
///
/// Shares the runner's memory out among its tasks. Each ready task waits here,
/// and the engine polls the gate while it has free slots, so the best ready
/// task starts next, as soon as it fits.
#[derive(Debug)]
pub(crate) struct RamGate {
    /// Which tasks wait and which hold memory.
    ledger: Mutex<RamLedger>,
    /// Wakes the engine when a task joins those that wait.
    waker: AtomicWaker,
}

impl RamGate {
    /// Opens the gate of a runner with `room` gigabytes for tasks that need
    /// what `needs` says.
    pub(super) fn new(needs: TaskRam, room: RunnerRam) -> Self {
        Self {
            ledger: Mutex::new(RamLedger::new(RamAccount::new(needs, room))),
            waker: AtomicWaker::new(),
        }
    }

    /// Locks the ledger.
    pub(super) fn lock_ledger(&self) -> MutexGuard<'_, RamLedger> {
        self.ledger.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Holds `task` back and returns what resolves when it may start. A lower
    /// `priority` starts first.
    pub(super) fn hold_task(
        &self,
        task: TaskKey,
        priority: f64,
    ) -> oneshot::Receiver<()> {
        let (open, wait) = oneshot::channel();
        self.lock_ledger().held.push(HeldTask {
            task,
            priority,
            open,
        });
        self.waker.wake();
        wait
    }

    /// Lets the best waiting task start when it fits and one of `idle` slots is
    /// left for it, and is ready when it did. Wakes `cx` when a task joins.
    pub(super) fn poll_held(
        &self,
        idle: usize,
        cx: &mut Context<'_>,
    ) -> Poll<()> {
        self.waker.register(cx.waker());
        self.lock_ledger()
            .open_next(idle)
            .map_or(Poll::Pending, Poll::Ready)
    }
}
