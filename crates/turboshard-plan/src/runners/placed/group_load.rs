//! The planned work of one job group, and the runners that it fills.

use std::collections::BTreeMap;
use std::time::Duration;

use super::group_fleet::GroupFleet;
use crate::error::PlanError;
use crate::names::JobGroup;
use crate::request::plan::PlanRequest;
use crate::runners::count::RunnerCount;
use crate::runners::max::MaxRunners;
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

    /// Counts the runners that the formula wants for the time of `group` on its
    /// best pool, held to the least work per runner and to the runners that
    /// stay busy. Gives `None` when the group has no pool.
    pub(super) fn count_wanted(
        &self,
        classes: &[RoutingClass],
        group: &JobGroup,
        request: &PlanRequest,
    ) -> Option<RunnerCount> {
        let fleet = GroupFleet::list_fleet(classes, group, request);
        let best = fleet.best_shard()?;
        let wanted = RunnerCount::from_formula(self.time, best).limit_by_work(
            self.time,
            best,
            request.min_shard_work,
        );
        Some(wanted.min(self.count_busy_runners(&fleet)))
    }

    /// Counts the runners whose places, or whose memory, the group's tasks fill
    /// for as long as its longest task runs. The group cannot end before that
    /// task, so more runners would only wait for it.
    fn count_busy_runners(&self, fleet: &GroupFleet<'_>) -> RunnerCount {
        let lanes =
            |shard: &ShardProfile| u32::from(u8::from(shard.concurrency));
        let ram = |shard: &ShardProfile| shard.shared_ram().0;
        let wanted = fleet
            .count_holders(self.time, self.longest, lanes)
            .max(fleet.count_holders(self.ram_time, self.longest, ram));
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
