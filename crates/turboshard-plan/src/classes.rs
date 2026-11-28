//! Routing: each unit's eligible pools, and the classes that share them.

use std::collections::BTreeMap;

use crate::error::{List, PlanError, TaskCount, Unserved};
use crate::names::{CapName, JobGroup, ReasonText};
use crate::prepared::Prepared;
use crate::routing::{Class, PoolIndex, UnitIndex};
use crate::time::Milliseconds;
use crate::units::Unit;

/// Units whose eligible pools, best first, are the same list in one group.
type ClassKey = (usize, JobGroup, Vec<usize>);

impl Class {
    /// Groups the units into classes, fewest eligible pools first.
    pub(crate) fn form(
        prepared: &Prepared<'_>,
        units: &[Unit],
    ) -> Result<Vec<Self>, PlanError> {
        let (classes, unserved) = units.iter().enumerate().fold(
            (BTreeMap::<ClassKey, Vec<usize>>::new(), Vec::new()),
            |(mut classes, mut unserved), (at, unit)| {
                match Self::key(prepared, unit) {
                    Some(key) => classes.entry(key).or_default().push(at),
                    None => unserved.extend(Self::unserved(unit)),
                }
                (classes, unserved)
            },
        );
        if unserved.is_empty() {
            Ok(classes
                .into_iter()
                .map(|(key, members)| Self::of(units, key, &members))
                .collect())
        } else {
            Err(Self::no_eligible_pool(unserved))
        }
    }

    /// The unit's class key: its eligible pools in its best pool's group.
    fn key(prepared: &Prepared<'_>, unit: &Unit) -> Option<ClassKey> {
        let pools = &prepared.request.pools;
        let mut ranked: Vec<usize> = unit.eligible.iter().copied().collect();
        ranked.sort_by(|a, b| {
            let both = pools.get(*a).zip(pools.get(*b));
            let by = both
                .map_or(std::cmp::Ordering::Equal, |(x, y)| x.precedence(y));
            by.then(a.cmp(b))
        });
        let group = pools.get(*ranked.first()?)?.group.clone();
        ranked.retain(|at| {
            pools.get(*at).is_some_and(|pool| pool.group == group)
        });
        Some((ranked.len(), group, ranked))
    }

    /// The class of the units at these positions.
    fn of(units: &[Unit], key: ClassKey, members: &[usize]) -> Self {
        let (_, group, ranked) = key;
        let duration = members
            .iter()
            .filter_map(|at| units.get(*at))
            .map(|unit| unit.duration);
        let mut pools = ranked.into_iter().map(PoolIndex);
        let first_choice = pools.next().unwrap_or(PoolIndex(0));
        Self {
            group,
            units: members.iter().copied().map(UnitIndex).collect(),
            duration: duration.sum::<Milliseconds>(),
            first_choice,
            then: pools.collect(),
        }
    }

    /// A unit's tasks, each with the capabilities it needs.
    fn unserved(unit: &Unit) -> Vec<Unserved> {
        let needs: Vec<CapName> =
            unit.host.iter().chain(&unit.setup).cloned().collect();
        let each = |task: &crate::task::TaskKey| Unserved {
            task: task.clone(),
            needs: List(needs.clone()),
        };
        unit.tasks.iter().map(each).collect()
    }

    /// The error for tasks no pool can take.
    fn no_eligible_pool(tasks: Vec<Unserved>) -> PlanError {
        let count = TaskCount(u32::try_from(tasks.len()).unwrap_or(u32::MAX));
        let fix = ReasonText::from(
            "add the missing host capabilities to a pool's `has`, \
             remove a refusal, or add a pool to the profile",
        );
        PlanError::NoEligiblePool {
            count,
            tasks: List(tasks),
            fix,
        }
    }
}
