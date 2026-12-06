//! Filling the runners round by round.

use super::ShardPlacer;
use super::group_wants::GroupWants;
use crate::duration::to_float_millis;
use crate::names::JobGroup;
use crate::plan_error::PlanError;
use crate::routing_class::RoutingClass;

impl ShardPlacer<'_> {
    /// The runners a group has so far.
    fn count_group_runners(&self, group: &JobGroup) -> usize {
        let own = self.classes.iter().zip(&self.given);
        let own = own.filter(|(class, _)| class.group == *group);
        own.map(|(_, runners)| runners.len()).sum()
    }

    /// Gives the class at `at` a runner from `pool`.
    fn give_runner(&mut self, at: usize, pool: usize) {
        self.given
            .get_mut(at)
            .into_iter()
            .for_each(|own| own.push(pool));
    }

    /// Round one: every class gets a runner before any class gets a second.
    pub(super) fn give_first_runners(&mut self) -> Result<(), PlanError> {
        let classes = self.classes;
        classes.iter().enumerate().try_for_each(|(at, class)| {
            let taken = self.take_runner(class);
            let pool = taken.map_or_else(|| self.queue_runner(class), Ok)?;
            self.give_runner(at, pool);
            Ok(())
        })
    }

    /// Whether a class can take another runner.
    fn can_take_more(
        &self,
        at: usize,
        class: &RoutingClass,
        want: &GroupWants,
    ) -> bool {
        let have = self.given.get(at).map_or(0, Vec::len);
        let wanted = want.get(&class.group).copied().unwrap_or(0);
        have < class.units.len()
            && self.count_group_runners(&class.group) < wanted
            && class.pools.iter().any(|at| self.has_room(*at))
    }

    /// Planned time per runner of a class so far.
    fn estimate_time_per_runner(&self, at: usize, class: &RoutingClass) -> f64 {
        let have = self.given.get(at).map_or(1, Vec::len).max(1);
        to_float_millis(class.duration)
            / f64::from(u32::try_from(have).unwrap_or(1))
    }

    /// Round two: each further runner goes to the class with most time each.
    pub(super) fn give_more_runners(&mut self, want: &GroupWants) {
        let classes = self.classes;
        let rounds: usize = classes.iter().map(|class| class.units.len()).sum();
        (0..rounds)
            .map_while(|_| {
                let waiting = classes.iter().enumerate();
                let waiting =
                    waiting.filter(|(at, c)| self.can_take_more(*at, c, want));
                let (at, class) = waiting.max_by(|(a, x), (b, y)| {
                    self.estimate_time_per_runner(*a, x)
                        .total_cmp(&self.estimate_time_per_runner(*b, y))
                        .then(b.cmp(a))
                })?;
                let pool = self.take_runner(class)?;
                self.give_runner(at, pool);
                Some(())
            })
            .for_each(drop);
    }
}
