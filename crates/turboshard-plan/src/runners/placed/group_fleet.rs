//! The runners that a job group would get, and how many of them its work fills.

use std::cmp::Ordering;
use std::time::Duration;

use crate::names::JobGroup;
use crate::request::plan::PlanRequest;
use crate::runners::pool::{FleetKind, RunnerPool};
use crate::runners::profile::ShardProfile;
use crate::runners::routing::RoutingClass;

/// The free runners of one pool.
struct FreePool<'a> {
    /// The size and speed of each runner.
    shard: &'a ShardProfile,
    /// How many are free, or `None` for a pool with no limit.
    free: Option<u16>,
}

/// The pools that a job group's classes may use, best first.
pub(super) struct GroupFleet<'a>(Vec<FreePool<'a>>);

impl<'a> GroupFleet<'a> {
    /// Lists the pools of `group` with what the request knows of their fleets.
    pub(super) fn list_fleet(
        classes: &[RoutingClass],
        group: &JobGroup,
        request: &'a PlanRequest,
    ) -> Self {
        let own = classes.iter().filter(|class| class.group == *group);
        let mut pools: Vec<(usize, &RunnerPool)> = own
            .flat_map(|class| &class.pools)
            .filter_map(|at| Some((*at, request.pools.get(*at)?)))
            .collect();
        pools.sort_by(|(at, pool), (to, other)| {
            let by: Ordering = pool.compare_precedence(other);
            by.then(at.cmp(to))
        });
        pools.dedup_by_key(|(at, _)| *at);
        let free = |pool: &RunnerPool| {
            let census = request.fleets.get(&pool.name).copied();
            (pool.fleet == FleetKind::Fixed)
                .then_some(census.unwrap_or_default().free.0)
        };
        let parts = pools.into_iter().map(|(_, pool)| FreePool {
            shard: &pool.shard,
            free: free(pool),
        });
        Self(parts.collect())
    }

    /// Returns the profile of the best pool, or `None` when there is none.
    pub(super) fn best_shard(&self) -> Option<&'a ShardProfile> {
        self.0.first().map(|pool| pool.shard)
    }

    /// Counts the runners that hold `work` for as long as the best pool takes
    /// for the `longest` task, the free ones of the best pools first. `places`
    /// tells how much of the work a runner holds at a time. What the free
    /// runners leave waits for the best pool.
    pub(super) fn count_holders(
        &self,
        work: Duration,
        longest: Duration,
        places: impl Fn(&ShardProfile) -> u32,
    ) -> u128 {
        let hold = |pool: &FreePool<'_>| {
            self.measure_hold(pool.shard, longest, places(pool.shard))
        };
        let start = (work.as_millis(), 0_u128);
        let (left, count) = self.0.iter().fold(start, |(left, count), pool| {
            let wanted = left.div_ceil(hold(pool));
            let given = pool.free.map_or(wanted, |n| wanted.min(n.into()));
            let taken = given.saturating_mul(hold(pool));
            (left.saturating_sub(taken), count.saturating_add(given))
        });
        let waiting =
            self.0.first().map_or(0, |best| left.div_ceil(hold(best)));
        count.saturating_add(waiting)
    }

    /// Returns the recorded time, in milliseconds, of the work that a runner of
    /// `shard` finishes in its `places` while the best pool works on a task of
    /// the recorded time `longest`. A full runner of either pool slows its
    /// tasks down by its shared speed.
    fn measure_hold(
        &self,
        shard: &ShardProfile,
        longest: Duration,
        places: u32,
    ) -> u128 {
        let best = self.best_shard().filter(|best| *best != shard);
        let each = best.map_or(longest, |best| {
            let taken = best.time_factor.scale_duration(longest);
            let alone = shard.time_factor.normalize_duration(taken);
            alone
                .saturating_mul(shard.lane_speed().into())
                .checked_div(best.lane_speed().into())
                .unwrap_or(alone)
        });
        each.as_millis().saturating_mul(places.into()).max(1)
    }
}

#[cfg(test)]
mod group_fleet_tests;
