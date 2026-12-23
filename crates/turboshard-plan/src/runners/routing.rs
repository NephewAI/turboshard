//! Routing classes, which group units that share one list of eligible pools.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::duration::sum_saturating;
use crate::error::PlanError;
use crate::error::counts::UnservedTask;
use crate::names::{CapName, JobGroup};
use crate::request::prepared::PreparedRequest;
use crate::shards::unit::ShardUnit;

/// A set of units in one job group that share the same list of eligible pools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoutingClass {
    /// The job group of the eligible pools.
    pub(crate) group: JobGroup,
    /// The positions of the units, which fill only this class's shards.
    pub(crate) units: Vec<usize>,
    /// The positions of the eligible pools, best first.
    pub(crate) pools: Vec<usize>,
    /// The total planned time of the units.
    pub(crate) duration: Duration,
    /// The planned time of the longest task that runs for the units.
    pub(crate) longest: Duration,
    /// The memory that the units' tasks hold over their planned times, where
    /// one gigabyte held for a second counts as a second.
    pub(crate) ram_time: Duration,
}

/// The properties that units share to form one class, ordered so that classes
/// with fewer pools come first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ClassKey {
    /// The number of eligible pools.
    pool_count: usize,
    /// The job group of the eligible pools.
    group: JobGroup,
    /// The positions of the eligible pools, best first.
    pools: Vec<usize>,
}

impl RoutingClass {
    /// Groups the units into classes, fewest eligible pools first, or fails
    /// when a unit has no eligible pool.
    pub(crate) fn form_classes(
        prepared: &PreparedRequest<'_>,
        units: &[ShardUnit],
    ) -> Result<Vec<Self>, PlanError> {
        let (classes, unserved) = units.iter().enumerate().fold(
            (BTreeMap::<ClassKey, Vec<usize>>::new(), Vec::new()),
            |(mut classes, mut unserved), (at, unit)| {
                Self::derive_class_key(prepared, unit).map_or_else(
                    || unserved.extend(Self::list_unserved_tasks(unit)),
                    |key| classes.entry(key).or_default().push(at),
                );
                (classes, unserved)
            },
        );
        if unserved.is_empty() {
            Ok(classes
                .into_iter()
                .map(|(key, members)| Self::from_members(units, key, &members))
                .collect())
        } else {
            Err(PlanError::NoEligiblePool { tasks: unserved })
        }
    }

    /// Returns the unit's class key, which holds its eligible pools in the job
    /// group of its best pool.
    fn derive_class_key(
        prepared: &PreparedRequest<'_>,
        unit: &ShardUnit,
    ) -> Option<ClassKey> {
        let pools = &prepared.request.pools;
        let mut ranked: Vec<usize> = unit.eligible.iter().copied().collect();
        ranked.sort_by(|a, b| {
            let both = pools.get(*a).zip(pools.get(*b));
            let by = both.map_or(std::cmp::Ordering::Equal, |(x, y)| {
                x.compare_precedence(y)
            });
            by.then(a.cmp(b))
        });
        let group = pools.get(*ranked.first()?)?.group.clone();
        ranked.retain(|at| {
            pools.get(*at).is_some_and(|pool| pool.group == group)
        });
        Some(ClassKey {
            pool_count: ranked.len(),
            group,
            pools: ranked,
        })
    }

    /// Builds the class of the units at these positions.
    fn from_members(
        units: &[ShardUnit],
        key: ClassKey,
        members: &[usize],
    ) -> Self {
        let ClassKey { group, pools, .. } = key;
        let held = members.iter().filter_map(|at| units.get(*at));
        Self {
            group,
            units: members.to_vec(),
            pools,
            duration: sum_saturating(held.clone().map(|unit| unit.duration)),
            longest: held
                .clone()
                .map(|unit| unit.longest)
                .max()
                .unwrap_or_default(),
            ram_time: sum_saturating(held.map(|unit| unit.ram_time)),
        }
    }

    /// Lists a unit's tasks, each with the capabilities that it needs.
    fn list_unserved_tasks(unit: &ShardUnit) -> Vec<UnservedTask> {
        let needs: Vec<CapName> =
            unit.host.iter().chain(&unit.setup).cloned().collect();
        let each = |task: &crate::tasks::input::TaskKey| UnservedTask {
            task: task.clone(),
            needs: needs.clone(),
        };
        unit.tasks.iter().map(each).collect()
    }
}
