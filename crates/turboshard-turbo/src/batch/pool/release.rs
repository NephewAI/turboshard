//! Starting the batch of a pool: opening its members' gates and logging it.

use super::TaskAdmission;
use super::ledger::PoolLedger;
use super::waiting::{NextRelease, Pool, Waiter};
use crate::batch::BATCH_LOG_TARGET;

impl PoolLedger {
    /// Starts the batch of the pool `next` names, which opens the gates of its
    /// best members up to the definition's cap.
    fn release_pool(&mut self, next: &NextRelease) -> Option<()> {
        let mut pool = self.pools.remove(&next.name)?;
        pool.held.sort_by(|a, b| a.priority.total_cmp(&b.priority));
        let room = usize::from(u16::from(pool.definition.max_members));
        let rest = pool.held.split_off(room.min(pool.held.len()));
        let number = self.next_batch;
        self.next_batch = number.wrapping_add(1);
        log_release(&pool.held, next);
        pool.held.iter().for_each(|waiter| {
            self.released.insert(waiter.task.clone(), number);
        });
        pool.held.into_iter().for_each(|waiter| {
            waiter.open.send(()).ok();
        });
        (!rest.is_empty()).then(|| {
            let definition = pool.definition;
            let held = rest;
            self.pools
                .insert(next.name.clone(), Pool { definition, held })
        });
        Some(())
    }

    /// Starts the batches that are due given `idle` slots that no ready task
    /// can use, up to one whose first member `admits` refuses, and tells
    /// whether any started.
    pub(super) fn release_due(
        &mut self,
        idle: usize,
        admits: &TaskAdmission<'_>,
    ) -> bool {
        let mut idle = idle;
        std::iter::from_fn(|| {
            let next = self.find_release(idle)?;
            admits(&next.first).then_some(())?;
            idle = idle.saturating_sub(1);
            self.release_pool(&next)
        })
        .count()
            > 0
    }
}

/// Logs the start of a batch of `members`, or the one member that runs alone.
fn log_release(members: &[Waiter], next: &NextRelease) {
    let why = next.why.describe_reason();
    let tasks: Vec<String> = members
        .iter()
        .map(|waiter| waiter.task.to_string())
        .collect();
    let what = match tasks.as_slice() {
        [alone] => format!("{alone} runs alone"),
        _ => format!("{} members start together", tasks.len()),
    };
    tracing::info!(
        target: BATCH_LOG_TARGET,
        "batch `{}`: {what}: {why}",
        next.name,
    );
}
