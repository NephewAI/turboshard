//! A runner's units before they are numbered and rendered.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::duration::DurationMillis;
use crate::names::CapName;
use crate::runner_pool::RunnerPool;
use crate::task::TaskKey;

/// A runner's units, before it is numbered and rendered.
pub(crate) struct ShardDraft<'p> {
    /// The pool's position.
    pub(crate) at: usize,
    /// The pool.
    pub(crate) pool: &'p RunnerPool,
    /// The units' positions.
    pub(crate) units: Vec<usize>,
    /// Their task time.
    pub(crate) load: DurationMillis,
    /// The setups the shard runs, not counting those its pool has.
    pub(crate) setup: BTreeSet<CapName>,
    /// Every capability its units need, host and setup alike.
    pub(crate) needs: BTreeSet<CapName>,
    /// The time spent on those setups.
    pub(crate) setup_time: DurationMillis,
    /// Positions of every task that runs, prerequisites included.
    pub(crate) runs: BTreeSet<usize>,
    /// The planned tasks.
    pub(crate) planned: BTreeSet<TaskKey>,
}

impl<'p> ShardDraft<'p> {
    /// A runner of this pool with nothing on it.
    pub(crate) fn new(at: usize, pool: &'p RunnerPool) -> Self {
        Self {
            at,
            pool,
            units: Vec::new(),
            load: DurationMillis::default(),
            setup: BTreeSet::new(),
            needs: BTreeSet::new(),
            setup_time: DurationMillis::default(),
            runs: BTreeSet::new(),
            planned: BTreeSet::new(),
        }
    }
}

impl ShardDraft<'_> {
    /// Orders drafts by pool precedence, config position, then first task.
    pub(crate) fn compare_precedence(&self, other: &Self) -> Ordering {
        let pools = self
            .pool
            .compare_precedence(other.pool)
            .then(self.at.cmp(&other.at));
        pools.then_with(|| self.planned.first().cmp(&other.planned.first()))
    }
}
