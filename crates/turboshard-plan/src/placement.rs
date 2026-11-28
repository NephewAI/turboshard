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
use crate::max::{MATRIX_LIMIT, Max};
use crate::names::JobGroup;
use crate::pool::Pool;
use crate::routing::{Class, PoolIndex};

use filler::Filler;

pub use placed::PlacedRunners;

/// A pool and, for a fixed fleet, its free runners.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct Slot {
    /// The pool.
    pub pool: Pool,
    /// Free runners of a fixed fleet; none for a pool with no limit.
    pub free: Option<FreeRunners>,
}

/// The classes of a plan and the pools their runners come from.
#[derive(Debug, Clone, PartialEq, TypeGenerator)]
pub struct Placement {
    /// The pools of the profile, in config order.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub slots: Vec<Slot>,
    /// The classes, fewest eligible pools first.
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    pub classes: Vec<Class>,
}

impl Placement {
    /// Places runners: free fleet runners first, then pools with no capacity.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, Seconds, examples::OverflowOnly};
    ///
    /// // The runner count follows ADR 0228's table at concurrency 2.
    /// let table = [(1_500, 9), (3_000, 15), (5_000, 23), (9_000, 40)];
    /// for (seconds, runners) in table {
    ///     let run = OverflowOnly::run(Seconds(seconds));
    ///     let placed = run.place(None).unwrap();
    ///     assert_eq!(placed.runners(), RunnerCount(runners));
    /// }
    /// ```
    ///
    /// A max is a ceiling, not a target:
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, Seconds};
    /// use turboshard_plan::examples::OverflowOnly;
    ///
    /// let wide = OverflowOnly::run(Seconds(20_000));
    /// let capped = wide.place(Some("48".parse().unwrap())).unwrap();
    /// assert_eq!(capped.runners(), RunnerCount(48));
    /// assert_eq!(wide.place(None).unwrap().runners(), RunnerCount(89));
    /// ```
    ///
    /// nephew's sample run, 2,031 seconds with trx full, gets 11 runners:
    ///
    /// ```
    /// use turboshard_plan::{FreeRunners, RunnerCount, Seconds};
    /// use turboshard_plan::examples::Nephew;
    ///
    /// let run = Nephew::run(Seconds(2_031)).with_trx_free(FreeRunners(0));
    /// let placed = run.place(Some("48".parse().unwrap())).unwrap();
    /// assert_eq!(placed.runners_on(&Nephew::starsling()), RunnerCount(11));
    /// ```
    ///
    /// trx's free runners go first, and `StarSling` takes the rest:
    ///
    /// ```
    /// use turboshard_plan::{FreeRunners, RunnerCount, Seconds};
    /// use turboshard_plan::examples::Nephew;
    ///
    /// let run = Nephew::run(Seconds(9_000)).with_trx_free(FreeRunners(2));
    /// let placed = run.place(Some("48".parse().unwrap())).unwrap();
    /// assert_eq!(placed.runners_on(&Nephew::trx()), RunnerCount(2));
    /// assert_eq!(placed.runners_on(&Nephew::starsling()), RunnerCount(38));
    /// ```
    ///
    /// A big class can't starve a small one: each gets one runner first.
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, examples::TwoClasses};
    ///
    /// // 300 units fit only a box with 3 free; 2 units prefer a full trx.
    /// let placed = TwoClasses::big_and_small().place(None).unwrap();
    /// let per_class = placed.runners_per_class();
    /// assert_eq!(per_class, [RunnerCount(2), RunnerCount(1)]);
    /// ```
    ///
    /// With no max, GitHub's matrix limit holds and the plan warns:
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, Seconds, examples::OverflowOnly};
    ///
    /// let placed = OverflowOnly::run(Seconds(70_000)).place(None).unwrap();
    /// assert_eq!(placed.runners(), RunnerCount(256));
    /// assert!(placed.warns_that_the_matrix_is_full());
    /// ```
    pub fn place(&self, cap: Option<Max>) -> Result<PlacedRunners, PlanError> {
        let limit = cap.unwrap_or(MATRIX_LIMIT);
        self.check_classes_fit(limit)?;
        let mut filler = Filler::new(self, cap);
        filler.first_runners()?;
        filler.more_runners();
        Ok(filler.finish())
    }

    /// Fails when a group has more classes than the cap has runners.
    fn check_classes_fit(&self, limit: Max) -> Result<(), PlanError> {
        let mut counts: BTreeMap<&JobGroup, usize> = BTreeMap::new();
        for class in &self.classes {
            counts
                .entry(&class.group)
                .and_modify(|n| *n = n.saturating_add(1))
                .or_insert(1);
        }
        match counts
            .iter()
            .find(|(_, classes)| **classes > usize::from(limit.get()))
        {
            Some((group, classes)) => Err(PlanError::CapBelowClasses {
                group: (*group).clone(),
                classes: ClassCount(
                    u16::try_from(*classes).unwrap_or(u16::MAX),
                ),
                max: limit,
            }),
            None => Ok(()),
        }
    }

    /// The slot of a pool.
    fn slot(&self, pool: PoolIndex) -> Option<&Slot> {
        self.slots.get(pool.0)
    }

    /// The group's first-choice pool: the best pool any of its classes may use.
    fn first_choice(&self, group: &JobGroup) -> Option<&Slot> {
        let mut pools: Vec<PoolIndex> = self
            .classes
            .iter()
            .filter(|class| class.group == *group)
            .flat_map(Class::pools)
            .collect();
        pools.sort_by(|a, b| self.compare(*a, *b));
        pools.first().and_then(|pool| self.slot(*pool))
    }

    /// Orders pools by precedence, then config position.
    fn compare(&self, a: PoolIndex, b: PoolIndex) -> std::cmp::Ordering {
        let by_precedence = match (self.slot(a), self.slot(b)) {
            (Some(x), Some(y)) => x.pool.precedence(&y.pool),
            _ => std::cmp::Ordering::Equal,
        };
        by_precedence.then(a.cmp(&b))
    }
}

#[cfg(test)]
mod tests;
