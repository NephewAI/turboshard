//! The number of runners that each job group wants, from the formula, the cap
//! and the shard count.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::time::Duration;

use super::ShardPlacer;
use crate::duration::round_up_seconds;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::plan_note::PlanNote;
use crate::request::plan::PlanRequest;
use crate::runners::count::RunnerCount;
use crate::runners::max::{MATRIX_LIMIT, MaxRunners};
use crate::runners::pool::RunnerPool;
use crate::runners::profile::ShardProfile;
use crate::runners::routing::RoutingClass;
use crate::shards::count::ShardCount;
use crate::shards::plan::ReportCount;

/// The number of runners each job group wants.
pub(super) type GroupWants = BTreeMap<JobGroup, usize>;

/// The planned times, the class count and the unit count of one job group.
#[derive(Default)]
struct GroupLoad {
    /// The total planned time of the group's classes.
    time: Duration,
    /// The planned time of the group's longest task.
    longest: Duration,
    /// The memory that the group's tasks hold over their planned times, where
    /// one gigabyte held for a second counts as a second.
    ram_time: Duration,
    /// The number of classes in the group.
    classes: usize,
    /// The number of units across the group's classes.
    units: usize,
}

impl GroupLoad {
    /// Sums the load of each group across its classes.
    fn sum_group_loads(classes: &[RoutingClass]) -> BTreeMap<&JobGroup, Self> {
        classes.iter().fold(BTreeMap::new(), |mut loads, class| {
            let load: &mut Self = loads.entry(&class.group).or_default();
            load.time = load.time.saturating_add(class.duration);
            load.longest = load.longest.max(class.longest);
            load.ram_time = load.ram_time.saturating_add(class.ram_time);
            load.classes = load.classes.saturating_add(1);
            load.units = load.units.saturating_add(class.units.len());
            loads
        })
    }

    /// Gives the runners that the formula wants for the group's time, held to
    /// the least work per runner and to the runners that stay busy.
    fn count_runners(
        &self,
        shard: &ShardProfile,
        minimum: Duration,
    ) -> RunnerCount {
        RunnerCount::from_formula(self.time, shard)
            .limit_by_work(self.time, shard, minimum)
            .min(self.count_busy_runners(shard))
    }

    /// Counts the runners whose places, or whose memory, the group's tasks fill
    /// for as long as its longest task runs. The group cannot end before that
    /// task, so more runners would only wait for it.
    fn count_busy_runners(&self, shard: &ShardProfile) -> RunnerCount {
        let longest = self.longest.as_millis().max(1);
        let hold = |time: Duration, at_once: u32| {
            let each = longest.saturating_mul(u128::from(at_once));
            time.as_millis().div_ceil(each)
        };
        let places = u32::from(u8::from(shard.concurrency));
        let wanted = hold(self.time, places)
            .max(hold(self.ram_time, shard.shared_ram().0));
        RunnerCount(u16::try_from(wanted).unwrap_or(u16::MAX).max(1))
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
    /// Returns the best pool for the group, which is the highest-precedence
    /// pool any of its classes may use. Each class lists its pools best first.
    fn best_pool(&self, group: &JobGroup) -> Option<&RunnerPool> {
        let own = self.classes.iter().filter(|class| class.group == *group);
        let order = |a: &usize, b: &usize| {
            let (x, y) = (self.pools.get(*a), self.pools.get(*b));
            let by = x.zip(y).map(|(x, y)| x.compare_precedence(y));
            by.unwrap_or(Ordering::Equal).then(a.cmp(b))
        };
        let best = own
            .filter_map(|class| class.pools.first())
            .copied()
            .min_by(order);
        best.and_then(|at| self.pools.get(at))
    }

    /// Decides how many runners each group wants, within the cap and the least
    /// work per runner, and warns when the matrix is full.
    pub(super) fn group_wants(
        &mut self,
        request: &PlanRequest,
    ) -> Result<GroupWants, PlanError> {
        let (cap, shards) = (request.max, request.shards);
        let limit = cap.unwrap_or(MATRIX_LIMIT);
        let loads = GroupLoad::sum_group_loads(self.classes);
        loads.into_iter().try_fold(
            GroupWants::new(),
            |mut wants, (group, load)| {
                load.check_fits(group, limit)?;
                let pool = self.best_pool(group);
                let formula = pool.map(|pool| {
                    load.count_runners(&pool.shard, request.min_shard_work)
                });
                let full = formula.filter(|n| {
                    shards == ShardCount::Auto
                        && cap.is_none()
                        && n.exceeds_matrix()
                });
                self.notes.extend(full.map(|wanted| PlanNote::MatrixFull {
                    group: group.clone(),
                    wanted,
                    planned: round_up_seconds(load.time),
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
