//! Placement: which pool each runner of each class comes from.

mod filler;
mod outcome;
mod placed;
mod room;
mod tally;
mod wants;

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};

use crate::error::{ClassCount, PlanError};
use crate::free::FreeRunners;
use crate::max::{MATRIX_LIMIT, MaxRunners};
use crate::names::JobGroup;
use crate::pool::RunnerPool;
use crate::routing::{PoolIndex, RoutingClass};

use filler::RunnerFiller;

pub use placed::PlacedRunners;

/// A pool and, for a fixed fleet, its free runners.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct PoolSlot {
    /// The pool.
    pub pool: RunnerPool,
    /// Free runners of a fixed fleet; none for a pool with no limit.
    pub free: Option<FreeRunners>,
}

/// The classes of a plan and the pools their runners come from.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct RunnerPlacement {
    /// The pools of the profile, in config order.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub slots: Vec<PoolSlot>,
    /// The classes, fewest eligible pools first.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub classes: Vec<RoutingClass>,
}

impl RunnerPlacement {
    /// Places runners: free fleet runners first, then pools with no capacity.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{DurationSeconds, RunnerCount};
    /// use turboshard_plan::examples::OverflowOnly;
    ///
    /// // The runner count follows ADR 0228's table at concurrency 2.
    /// let table = [(1_500, 9), (3_000, 15), (5_000, 23), (9_000, 40)];
    /// for (seconds, runners) in table {
    ///     let run = OverflowOnly::from_seconds(DurationSeconds(seconds));
    ///     let placed = run.place_runners(None).unwrap();
    ///     assert_eq!(placed.total_runners(), RunnerCount(runners));
    /// }
    /// ```
    ///
    /// A max is a ceiling, not a target:
    ///
    /// ```
    /// use turboshard_plan::{DurationSeconds, RunnerCount};
    /// use turboshard_plan::examples::OverflowOnly;
    ///
    /// let wide = OverflowOnly::from_seconds(DurationSeconds(20_000));
    /// let capped = wide.place_runners(Some("48".parse().unwrap())).unwrap();
    /// let uncapped = wide.place_runners(None).unwrap();
    /// assert_eq!(capped.total_runners(), RunnerCount(48));
    /// assert_eq!(uncapped.total_runners(), RunnerCount(89));
    /// ```
    ///
    /// nephew's sample run, 2,031 seconds with trx full, gets 11 runners:
    ///
    /// ```
    /// use turboshard_plan::{DurationSeconds, FreeRunners, RunnerCount};
    /// use turboshard_plan::examples::NephewRun;
    ///
    /// let seconds = DurationSeconds(2_031);
    /// let run = NephewRun::from_seconds(seconds);
    /// let run = run.with_trx_free(FreeRunners(0));
    /// let placed = run.place_runners(Some("48".parse().unwrap())).unwrap();
    /// let starsling = NephewRun::starsling_pool();
    /// assert_eq!(placed.runners_on(&starsling), RunnerCount(11));
    /// ```
    ///
    /// trx's free runners go first, and `StarSling` takes the rest:
    ///
    /// ```
    /// use turboshard_plan::{DurationSeconds, FreeRunners, RunnerCount};
    /// use turboshard_plan::examples::NephewRun;
    ///
    /// let seconds = DurationSeconds(9_000);
    /// let run = NephewRun::from_seconds(seconds);
    /// let run = run.with_trx_free(FreeRunners(2));
    /// let placed = run.place_runners(Some("48".parse().unwrap())).unwrap();
    /// let trx = NephewRun::trx_pool();
    /// let starsling = NephewRun::starsling_pool();
    /// assert_eq!(placed.runners_on(&trx), RunnerCount(2));
    /// assert_eq!(placed.runners_on(&starsling), RunnerCount(38));
    /// ```
    ///
    /// A big class can't starve a small one: each gets one runner first.
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, examples::TwoClasses};
    ///
    /// // 300 units fit only a box with 3 free; 2 units prefer a full trx.
    /// let run = TwoClasses::build_big_and_small();
    /// let placed = run.place_runners(None).unwrap();
    /// let per_class = placed.runners_per_class();
    /// assert_eq!(per_class, [RunnerCount(2), RunnerCount(1)]);
    /// ```
    ///
    /// With no max, GitHub's matrix limit holds and the plan warns:
    ///
    /// ```
    /// use turboshard_plan::{DurationSeconds, RunnerCount};
    /// use turboshard_plan::examples::OverflowOnly;
    ///
    /// let run = OverflowOnly::from_seconds(DurationSeconds(70_000));
    /// let placed = run.place_runners(None).unwrap();
    /// assert_eq!(placed.total_runners(), RunnerCount(256));
    /// assert!(placed.warns_that_the_matrix_is_full());
    /// ```
    pub fn place_runners(
        &self,
        cap: Option<MaxRunners>,
    ) -> Result<PlacedRunners, PlanError> {
        let limit = cap.unwrap_or(MATRIX_LIMIT);
        self.check_classes_fit(limit)?;
        let mut filler = RunnerFiller::new(self, cap);
        filler.give_first_runners()?;
        filler.give_more_runners();
        Ok(filler.finish_runners())
    }

    /// Fails when a group has more classes than the cap has runners.
    fn check_classes_fit(&self, limit: MaxRunners) -> Result<(), PlanError> {
        let counts = self.classes.iter().fold(
            BTreeMap::<&JobGroup, usize>::new(),
            |mut counts, class| {
                let n = counts.entry(&class.group).or_default();
                *n = n.saturating_add(1);
                counts
            },
        );
        counts
            .iter()
            .find(|(_, classes)| **classes > usize::from(limit.as_count()))
            .map_or(Ok(()), |(group, classes)| {
                Err(PlanError::CapBelowClasses {
                    group: (*group).clone(),
                    classes: ClassCount(
                        u16::try_from(*classes).unwrap_or(u16::MAX),
                    ),
                    max: limit,
                })
            })
    }

    /// The slot of a pool.
    fn find_slot(&self, pool: PoolIndex) -> Option<&PoolSlot> {
        self.slots.get(pool.0)
    }

    /// The group's first-choice pool: the best pool any of its classes may use.
    fn first_choice(&self, group: &JobGroup) -> Option<&PoolSlot> {
        self.classes
            .iter()
            .filter(|class| class.group == *group)
            .flat_map(RoutingClass::best_pools)
            .min_by(|a, b| self.compare_pools(*a, *b))
            .and_then(|pool| self.find_slot(pool))
    }

    /// Orders pools by precedence, then config position.
    fn compare_pools(&self, a: PoolIndex, b: PoolIndex) -> std::cmp::Ordering {
        let by_precedence = match (self.find_slot(a), self.find_slot(b)) {
            (Some(x), Some(y)) => x.pool.compare_precedence(&y.pool),
            _ => std::cmp::Ordering::Equal,
        };
        by_precedence.then(a.cmp(&b))
    }
}

#[cfg(test)]
mod tests;
