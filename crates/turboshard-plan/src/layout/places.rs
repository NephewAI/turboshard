//! Each planned task's unit and shard.

use std::collections::BTreeMap;

use crate::plan::ShardRef;
use crate::routing::UnitIndex;
use crate::shard::Shard;
use crate::task::TaskKey;
use crate::units::UnitData;

/// Where a planned task went.
pub(super) struct Place {
    /// Its unit.
    pub(super) unit: UnitIndex,
    /// Its shard.
    pub(super) shard: ShardRef,
}

/// Each planned task's unit and shard.
pub(super) struct TaskPlaces(BTreeMap<TaskKey, Place>);

impl TaskPlaces {
    /// Maps each planned task to its unit and shard.
    pub(super) fn of(shards: &[Shard], units: &[UnitData]) -> Self {
        let mut refs = BTreeMap::new();
        for shard in shards {
            let group = shard.entry.group.clone();
            let shard_ref = ShardRef {
                group,
                index: shard.entry.index,
            };
            for at in &shard.units {
                let tasks =
                    units.get(at.0).into_iter().flat_map(|u| &u.unit.tasks);
                for task in tasks {
                    let place = Place {
                        unit: *at,
                        shard: shard_ref.clone(),
                    };
                    refs.insert(task.clone(), place);
                }
            }
        }
        Self(refs)
    }

    /// The unit and shard of a task.
    pub(super) fn get(&self, task: &TaskKey) -> Option<&Place> {
        self.0.get(task)
    }
}
