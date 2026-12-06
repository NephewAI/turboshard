//! How many runners each job group wants.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::ShardPlacer;
use crate::duration::{DurationMillis, DurationSeconds};
use crate::max_runners::{MATRIX_LIMIT, MaxRunners};
use crate::names::JobGroup;
use crate::plan_error::PlanError;
use crate::plan_note::PlanNote;
use crate::routing_class::RoutingClass;
use crate::runner_count::RunnerCount;
use crate::runner_pool::RunnerPool;
use crate::shard_count::ShardCount;
use crate::shard_plan::ReportCount;

/// The runners each group wants.
pub(super) type GroupWants = BTreeMap<JobGroup, usize>;

/// A group's planned time, classes and units.
struct GroupLoad {
    /// The classes' planned time.
    time: DurationMillis,
    /// How many classes the group has.
    classes: usize,
    /// How many units the group's classes hold.
    units: usize,
}

impl GroupLoad {
    /// The load of each group.
    fn sum_group_loads(classes: &[RoutingClass]) -> BTreeMap<&JobGroup, Self> {
        classes.iter().fold(BTreeMap::new(), |mut loads, class| {
            let load = loads.entry(&class.group).or_insert(Self {
                time: DurationMillis::default(),
                classes: 0,
                units: 0,
            });
            load.time = load.time.saturating_plus(class.duration);
            load.classes = load.classes.saturating_add(1);
            load.units = load.units.saturating_add(class.units.len());
            loads
        })
    }

    /// Fails when the group has more classes than the limit has runners.
    fn check_fits(
        &self,
        group: &JobGroup,
        limit: MaxRunners,
    ) -> Result<(), PlanError> {
        let count = u16::try_from(self.classes).unwrap_or(u16::MAX);
        let fits = count <= u16::from(limit);
        fits.then_some(())
            .ok_or_else(|| PlanError::CapBelowClasses {
                group: group.clone(),
                classes: ReportCount::from(self.classes),
                max: limit,
            })
    }
}

impl ShardPlacer<'_> {
    /// The pool at the front of the group: the best any of its classes may use.
    fn best_pool(&self, group: &JobGroup) -> Option<&RunnerPool> {
        let own = self.classes.iter().filter(|class| class.group == *group);
        let order = |a: &usize, b: &usize| {
            let (x, y) = (self.pools.get(*a), self.pools.get(*b));
            let by = x.zip(y).map(|(x, y)| x.compare_precedence(y));
            by.unwrap_or(Ordering::Equal).then(a.cmp(b))
        };
        let best = own.flat_map(|class| &class.pools).copied().min_by(order);
        best.and_then(|at| self.pools.get(at))
    }

    /// Each group's runners: the chosen count, within the cap.
    pub(super) fn group_wants(
        &mut self,
        cap: Option<MaxRunners>,
        shards: ShardCount,
    ) -> Result<GroupWants, PlanError> {
        let limit = cap.unwrap_or(MATRIX_LIMIT);
        let loads = GroupLoad::sum_group_loads(self.classes);
        loads.into_iter().try_fold(
            GroupWants::new(),
            |mut wants, (group, load)| {
                load.check_fits(group, limit)?;
                let pool = self.best_pool(group);
                let formula = pool.map(|pool| {
                    RunnerCount::from_formula(load.time, pool.shard.concurrency)
                });
                let full = formula.filter(|n| {
                    shards == ShardCount::Auto
                        && cap.is_none()
                        && n.exceeds_matrix()
                });
                self.notes.extend(full.map(|wanted| PlanNote::MatrixFull {
                    group: group.clone(),
                    wanted,
                    planned: DurationSeconds::from(load.time),
                }));
                let ceiling = usize::from(u16::from(limit));
                let wanted =
                    shards.want_runners(formula, load.classes, load.units);
                wants.extend(wanted.map(|n| (group.clone(), n.min(ceiling))));
                Ok(wants)
            },
        )
    }
}
