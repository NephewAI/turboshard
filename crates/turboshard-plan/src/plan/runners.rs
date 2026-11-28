//! How many runners a plan used, by group and by pool.

use std::collections::BTreeMap;

use super::Plan;
use crate::names::{JobGroup, PoolName};
use crate::note::Note;
use crate::runner_count::RunnerCount;

impl Plan {
    /// Shards of each job group.
    #[must_use]
    pub fn runners_per_group(&self) -> BTreeMap<JobGroup, RunnerCount> {
        let counts = self.shards.iter().fold(
            BTreeMap::<&JobGroup, usize>::new(),
            |mut counts, shard| {
                let count = counts.entry(&shard.entry.group).or_default();
                *count = count.saturating_add(1);
                counts
            },
        );
        counts
            .into_iter()
            .map(|(group, count)| (group.clone(), RunnerCount::of(count)))
            .collect()
    }

    /// Shards sent to one pool.
    #[must_use]
    pub fn runners_on(&self, pool: &PoolName) -> RunnerCount {
        let shards = self.shards.iter();
        RunnerCount::of(shards.filter(|s| s.entry.pool == *pool).count())
    }

    /// Whether the plan queued shards on a full fixed fleet.
    #[must_use]
    pub fn queues_on(&self, pool: &PoolName) -> bool {
        let queued = |note: &Note| match note {
            Note::Queued { pool: queued, .. } => queued == pool,
            Note::MatrixFull { .. } => false,
        };
        self.notes.iter().any(queued)
    }
}
