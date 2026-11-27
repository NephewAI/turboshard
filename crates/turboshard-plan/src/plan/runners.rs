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
        let mut groups: BTreeMap<JobGroup, usize> = BTreeMap::new();
        for shard in &self.shards {
            let count = groups.entry(shard.entry.group.clone()).or_default();
            *count = count.saturating_add(1);
        }
        let counted = groups.into_iter();
        counted
            .map(|(group, count)| (group, RunnerCount::of(count)))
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
