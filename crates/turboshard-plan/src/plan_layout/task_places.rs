//! Each planned task's unit and shard.

use std::collections::BTreeMap;

use crate::runner_shard::RunnerShard;
use crate::shard_plan::ShardRef;
use crate::shard_unit::ShardUnit;
use crate::shard_unit::UnitIndex;
use crate::task::TaskKey;

/// Where a planned task went.
pub(super) struct TaskPlace {
    /// Its unit.
    pub(super) unit: UnitIndex,
    /// Its shard.
    pub(super) shard: ShardRef,
}

/// Each planned task's unit and shard.
pub(super) struct TaskPlaces(BTreeMap<TaskKey, TaskPlace>);

impl TaskPlaces {
    /// Maps each planned task to its unit and shard.
    pub(super) fn from_shards(
        shards: &[RunnerShard],
        units: &[ShardUnit],
    ) -> Self {
        let seats = shards
            .iter()
            .flat_map(|shard| shard.units.iter().map(move |at| (shard, at)));
        let refs = seats.flat_map(|(shard, at)| {
            let tasks = units.get(*at).into_iter().flat_map(|u| &u.tasks);
            tasks.map(move |task| {
                let shard = ShardRef {
                    group: shard.entry.group.clone(),
                    index: shard.entry.index,
                };
                (
                    task.clone(),
                    TaskPlace {
                        unit: UnitIndex(*at),
                        shard,
                    },
                )
            })
        });
        Self(refs.collect())
    }

    /// The unit and shard of a task.
    pub(super) fn find_place(&self, task: &TaskKey) -> Option<&TaskPlace> {
        self.0.get(task)
    }
}
