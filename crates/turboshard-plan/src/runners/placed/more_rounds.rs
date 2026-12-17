//! The rounds after the first runners: the further runners from free
//! capacity, then the queued ones.

use super::ShardPlacer;
use super::group_wants::GroupWants;
use crate::runners::routing::RoutingClass;

impl<'a> ShardPlacer<'a> {
    /// Estimates the planned time per runner of a class, in seconds, with the
    /// runners it has so far.
    fn estimate_time_per_runner(&self, at: usize, class: &RoutingClass) -> f64 {
        let have = self.given.get(at).map_or(1, Vec::len).max(1);
        class.duration.as_secs_f64()
            / f64::from(u32::try_from(have).unwrap_or(1))
    }

    /// Picks the class that most needs another runner, among those that
    /// `eligible` accepts, by the most planned time per runner.
    fn pick_neediest_class(
        &self,
        eligible: impl Fn(usize, &RoutingClass) -> bool,
    ) -> Option<(usize, &'a RoutingClass)> {
        let waiting = self.classes.iter().enumerate();
        let waiting = waiting.filter(|(at, class)| eligible(*at, class));
        waiting.max_by(|(a, x), (b, y)| {
            self.estimate_time_per_runner(*a, x)
                .total_cmp(&self.estimate_time_per_runner(*b, y))
                .then(b.cmp(a))
        })
    }

    /// Round two: each further runner goes to the class with the most planned
    /// time per runner, from the pools that have free runners.
    pub(super) fn give_more_runners(&mut self, want: &GroupWants) {
        let rounds: usize =
            self.classes.iter().map(|class| class.units.len()).sum();
        (0..rounds)
            .map_while(|_| {
                let (at, class) = self.pick_neediest_class(|at, class| {
                    self.can_take_more(at, class, want)
                })?;
                let pool = self.take_runner(class)?;
                self.give_runner(at, pool);
                Some(())
            })
            .for_each(drop);
    }

    /// Round three: the runners that free runners did not cover are queued,
    /// each for the class with the most planned time per runner.
    pub(super) fn queue_more_runners(&mut self, want: &GroupWants) {
        let rounds: usize =
            self.classes.iter().map(|class| class.units.len()).sum();
        (0..rounds)
            .map_while(|_| {
                let (at, class) = self.pick_neediest_class(|at, class| {
                    self.is_under_want(at, class, want)
                })?;
                let pool = self.queue_runner(at, class).ok()?;
                self.give_runner(at, pool);
                Some(())
            })
            .for_each(drop);
    }
}
