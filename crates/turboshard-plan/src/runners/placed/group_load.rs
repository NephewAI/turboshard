//! The planned work of one job group, and the runners that it fills.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::time::Duration;

use crate::error::PlanError;
use crate::names::JobGroup;
use crate::request::plan::PlanRequest;
use crate::runners::count::RunnerCount;
use crate::runners::max::MaxRunners;
use crate::runners::pool::RunnerPool;
use crate::runners::profile::ShardProfile;
use crate::runners::routing::RoutingClass;
use crate::shards::plan::ReportCount;

/// The planned times, the class count and the unit count of one job group.
#[derive(Default)]
pub(super) struct GroupLoad {
    /// The total planned time of the group's classes.
    pub(super) time: Duration,
    /// The planned time of the group's longest task.
    longest: Duration,
    /// The memory that the group's tasks hold over their planned times, where
    /// one gigabyte held for a second counts as a second.
    ram_time: Duration,
    /// The number of classes in the group.
    pub(super) classes: usize,
    /// The number of units across the group's classes.
    pub(super) units: usize,
}

impl GroupLoad {
    /// Sums the load of each group across its classes.
    pub(super) fn sum_group_loads(
        classes: &[RoutingClass],
    ) -> BTreeMap<&JobGroup, Self> {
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

    /// Counts the runners that `group` wants on its best pool, or gives `None`
    /// when it has no pool.
    pub(super) fn count_on_best_pool(
        &self,
        classes: &[RoutingClass],
        group: &JobGroup,
        request: &PlanRequest,
    ) -> Option<RunnerCount> {
        let pools = &request.pools;
        let pool = RoutingClass::find_best_pool(classes, group, pools)?;
        Some(self.count_runners(&pool.shard, request.min_shard_work))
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
    pub(super) fn check_fits(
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

impl RoutingClass {
    /// Returns the best pool for the group, which is the highest-precedence
    /// pool any of its classes may use. Each class lists its pools best first.
    fn find_best_pool<'a>(
        classes: &[Self],
        group: &JobGroup,
        pools: &'a [RunnerPool],
    ) -> Option<&'a RunnerPool> {
        let own = classes.iter().filter(|class| class.group == *group);
        let order = |a: &usize, b: &usize| {
            let (x, y) = (pools.get(*a), pools.get(*b));
            let by = x.zip(y).map(|(x, y)| x.compare_precedence(y));
            by.unwrap_or(Ordering::Equal).then(a.cmp(b))
        };
        let best = own
            .filter_map(|class| class.pools.first())
            .copied()
            .min_by(order);
        best.and_then(|at| pools.get(at))
    }
}
