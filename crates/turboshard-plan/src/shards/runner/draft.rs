//! The [`ShardDraft`] type: a runner's units before they are numbered and
//! rendered.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::names::CapName;
use crate::runners::pool::RunnerPool;
use crate::tasks::input::TaskKey;

/// A runner's units and capabilities before the runner is numbered and rendered
/// as a shard.
pub(crate) struct ShardDraft<'p> {
    /// The position of the pool in the profile.
    pub(crate) at: usize,
    /// The pool that the runner belongs to.
    pub(crate) pool: &'p RunnerPool,
    /// The positions of the units on the runner.
    pub(crate) units: Vec<usize>,
    /// The total task time on the runner.
    pub(crate) load: Duration,
    /// The memory that the runner's tasks hold over their planned times, where
    /// one gigabyte held for a second counts as a second.
    pub(crate) ram_time: Duration,
    /// The setups that the shard runs, not counting those that its pool already
    /// has.
    pub(crate) setup: BTreeSet<CapName>,
    /// Every capability that the runner's units need, both host and setup.
    pub(crate) needs: BTreeSet<CapName>,
    /// The task time of the units that wait for each of those setups.
    pub(crate) setup_load: BTreeMap<CapName, Duration>,
    /// The task time of the units that hold each setup back, because their
    /// tasks are tagged `before:` it.
    pub(crate) delay_load: BTreeMap<CapName, Duration>,
    /// The positions of every task that runs on the runner, prerequisites
    /// included.
    pub(crate) runs: BTreeSet<usize>,
    /// The planned tasks on the runner.
    pub(crate) planned: BTreeSet<TaskKey>,
}

impl<'p> ShardDraft<'p> {
    /// Creates a draft for a runner of this pool, with nothing on it.
    pub(crate) fn new(at: usize, pool: &'p RunnerPool) -> Self {
        Self {
            at,
            pool,
            units: Vec::new(),
            load: Duration::ZERO,
            ram_time: Duration::ZERO,
            setup: BTreeSet::new(),
            needs: BTreeSet::new(),
            setup_load: BTreeMap::new(),
            delay_load: BTreeMap::new(),
            runs: BTreeSet::new(),
            planned: BTreeSet::new(),
        }
    }
}

impl ShardDraft<'_> {
    /// Orders drafts by pool precedence, then by config position, then by first
    /// task.
    pub(crate) fn compare_precedence(&self, other: &Self) -> Ordering {
        let pools = self
            .pool
            .compare_precedence(other.pool)
            .then(self.at.cmp(&other.at));
        pools.then_with(|| self.planned.first().cmp(&other.planned.first()))
    }
}
