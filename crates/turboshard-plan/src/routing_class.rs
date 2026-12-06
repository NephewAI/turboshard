//! Routing classes: units that share one list of eligible pools.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::duration::sum_saturating;
use crate::names::{CapName, JobGroup, ReasonText};
use crate::plan_error::{CommaList, PlanError, UnservedTask};
use crate::prepared_request::PreparedRequest;
use crate::shard_plan::ReportCount;
use crate::shard_unit::ShardUnit;

/// Units that share one list of eligible pools, in one job group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoutingClass {
    /// The job group of the pools.
    pub(crate) group: JobGroup,
    /// The units' positions, which fill only this class's shards.
    pub(crate) units: Vec<usize>,
    /// The eligible pools' positions, best first.
    pub(crate) pools: Vec<usize>,
    /// Their planned time.
    pub(crate) duration: Duration,
}

/// What units share to be one class; orders classes by fewest pools first.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ClassKey {
    /// How many pools are eligible.
    pool_count: usize,
    /// The job group of the pools.
    group: JobGroup,
    /// The eligible pools' positions, best first.
    pools: Vec<usize>,
}

impl RoutingClass {
    /// Groups the units into classes, fewest eligible pools first.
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
            Err(PlanError::from(unserved))
        }
    }

    /// The unit's class key: its eligible pools in its best pool's group.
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

    /// The class of the units at these positions.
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
            duration: sum_saturating(held.map(|unit| unit.duration)),
        }
    }

    /// A unit's tasks, each with the capabilities it needs.
    fn list_unserved_tasks(unit: &ShardUnit) -> Vec<UnservedTask> {
        let needs: Vec<CapName> =
            unit.host.iter().chain(&unit.setup).cloned().collect();
        let each = |task: &crate::task::TaskKey| UnservedTask {
            task: task.clone(),
            needs: CommaList(needs.clone()),
        };
        unit.tasks.iter().map(each).collect()
    }
}

impl From<Vec<UnservedTask>> for PlanError {
    /// The error for tasks no pool can take.
    fn from(tasks: Vec<UnservedTask>) -> Self {
        let count = ReportCount::from(tasks.len());
        let fix = ReasonText::from(
            "add the missing host capabilities to a pool's `has`, \
             remove a refusal, or add a pool to the profile",
        );
        Self::NoEligiblePool {
            count,
            tasks: CommaList(tasks),
            fix,
        }
    }
}
