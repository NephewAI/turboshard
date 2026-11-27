//! Placement: which pool each runner of each class comes from.

use std::collections::{BTreeMap, BTreeSet};

use bolero_generator::{TypeGenerator, produce};

use crate::error::{ClassCount, List, PlanError};
use crate::free::FreeRunners;
use crate::max::{MATRIX_LIMIT, Max};
use crate::names::{JobGroup, PoolName};
use crate::note::Note;
use crate::pool::{OnFull, Pool};
use crate::routing::{Class, PoolIndex};
use crate::runner_count::{GroupMilliseconds, RunnerCount};
use crate::time::{Milliseconds, Seconds};

/// A group's planned milliseconds and its number of classes.
type GroupLoad = (u64, usize);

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

/// Where every runner of a placement comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacedRunners {
    /// Each slot's pool name.
    names: Vec<PoolName>,
    /// Each class's job group.
    groups: Vec<JobGroup>,
    /// Each class's runners, by pool.
    pub(crate) runners: Vec<Vec<PoolIndex>>,
    /// What each group's formula wanted.
    wanted: BTreeMap<JobGroup, RunnerCount>,
    /// Pools whose full fleets were queued on.
    queued: BTreeSet<PoolIndex>,
    /// Warnings.
    notes: Vec<Note>,
}

/// Round-by-round state of filling the runners.
struct Filler<'a> {
    /// The placement being filled.
    placement: &'a Placement,
    /// Runners each group may have.
    want: BTreeMap<JobGroup, usize>,
    /// Runners each group has so far.
    used: BTreeMap<JobGroup, usize>,
    /// Free runners left per slot; none for no limit.
    left: Vec<Option<u16>>,
    /// Each class's runners so far.
    runners: Vec<Vec<PoolIndex>>,
    /// Pools queued on.
    queued: BTreeSet<PoolIndex>,
    /// Warnings so far.
    notes: Vec<Note>,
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
    /// for (seconds, runners) in [(1_500, 9), (3_000, 15), (5_000, 23), (9_000, 40)] {
    ///     let placed = OverflowOnly::run(Seconds(seconds)).place(None).unwrap();
    ///     assert_eq!(placed.runners(), RunnerCount(runners));
    /// }
    /// ```
    ///
    /// A max is a ceiling, not a target:
    ///
    /// ```
    /// use turboshard_plan::{Max, RunnerCount, Seconds, examples::OverflowOnly};
    ///
    /// let wide = OverflowOnly::run(Seconds(20_000));
    /// assert_eq!(wide.place(Some(Max(48))).unwrap().runners(), RunnerCount(48));
    /// assert_eq!(wide.place(None).unwrap().runners(), RunnerCount(89));
    /// ```
    ///
    /// nephew's sample run, 2,031 planned seconds with trx full, gets 11 runners:
    ///
    /// ```
    /// use turboshard_plan::{FreeRunners, Max, RunnerCount, Seconds, examples::Nephew};
    ///
    /// let run = Nephew::run(Seconds(2_031)).with_trx_free(FreeRunners(0));
    /// let placed = run.place(Some(Max(48))).unwrap();
    /// assert_eq!(placed.runners_on(&Nephew::starsling()), RunnerCount(11));
    /// ```
    ///
    /// trx's free runners go first, and `StarSling`, with no capacity, takes the rest:
    ///
    /// ```
    /// use turboshard_plan::{FreeRunners, Max, RunnerCount, Seconds, examples::Nephew};
    ///
    /// let run = Nephew::run(Seconds(9_000)).with_trx_free(FreeRunners(2));
    /// let placed = run.place(Some(Max(48))).unwrap();
    /// assert_eq!(placed.runners_on(&Nephew::trx()), RunnerCount(2));
    /// assert_eq!(placed.runners_on(&Nephew::starsling()), RunnerCount(38));
    /// ```
    ///
    /// A big class can't starve a small one: each gets a runner before any gets two.
    ///
    /// ```
    /// use turboshard_plan::{RunnerCount, examples::TwoClasses};
    ///
    /// // 300 units fit only a box with 3 free; 2 plain units prefer a full trx.
    /// let placed = TwoClasses::big_and_small().place(None).unwrap();
    /// assert_eq!(placed.runners_per_class(), [RunnerCount(2), RunnerCount(1)]);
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
            .find(|(_, classes)| **classes > usize::from(limit.runners()))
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

    /// The group's first-choice pool: the best of every pool its classes may use.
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

impl<'a> Filler<'a> {
    /// Starts with no runners, and works out what each group wants.
    fn new(placement: &'a Placement, cap: Option<Max>) -> Self {
        let mut notes = Vec::new();
        let want = Self::wanted(placement, cap, &mut notes);
        Self {
            placement,
            want,
            used: BTreeMap::new(),
            left: placement
                .slots
                .iter()
                .map(|slot| slot.free.map(|free| free.0))
                .collect(),
            runners: placement.classes.iter().map(|_| Vec::new()).collect(),
            queued: BTreeSet::new(),
            notes,
        }
    }

    /// Runners each group wants: the formula, at least one per class, within the cap.
    fn wanted(
        placement: &Placement,
        cap: Option<Max>,
        notes: &mut Vec<Note>,
    ) -> BTreeMap<JobGroup, usize> {
        let mut by_group: BTreeMap<&JobGroup, GroupLoad> = BTreeMap::new();
        for class in &placement.classes {
            let (time, classes) = by_group.entry(&class.group).or_default();
            *time = time.saturating_add(class.duration.0);
            *classes = classes.saturating_add(1);
        }
        let mut want = BTreeMap::new();
        for (group, load) in by_group {
            let ceiling = cap.unwrap_or(MATRIX_LIMIT).runners();
            if let Some(wanted) =
                Self::group_wants(placement, group, load, cap, notes)
            {
                want.insert(group.clone(), wanted.min(usize::from(ceiling)));
            }
        }
        want
    }

    /// What one group's formula wants, with a note when it passes the matrix.
    fn group_wants(
        placement: &Placement,
        group: &JobGroup,
        (time, classes): GroupLoad,
        cap: Option<Max>,
        notes: &mut Vec<Note>,
    ) -> Option<usize> {
        let planned =
            GroupMilliseconds(u32::try_from(time).unwrap_or(u32::MAX));
        let concurrency = placement.first_choice(group)?.pool.shard.concurrency;
        let formula = RunnerCount::formula(planned, concurrency);
        if cap.is_none() && RunnerCount::exceeds_matrix(planned, concurrency) {
            let planned = Seconds::from(Milliseconds(time));
            let group = group.clone();
            notes.push(Note::MatrixFull {
                group,
                wanted: formula,
                planned,
            });
        }
        Some(usize::from(formula.0).max(classes))
    }

    /// Whether a slot's fleet has a runner left to give.
    fn has_room(&self, pool: PoolIndex) -> bool {
        match self.left.get(pool.0) {
            Some(Some(free)) => *free > 0,
            Some(None) => true,
            None => false,
        }
    }

    /// One runner from the class's best pool with room.
    fn take(&mut self, class: &Class) -> Option<PoolIndex> {
        let pool = class.pools().find(|pool| self.has_room(*pool))?;
        if let Some(Some(free)) = self.left.get_mut(pool.0) {
            *free = free.saturating_sub(1);
        }
        Some(pool)
    }

    /// Every pool is a full fixed fleet, so the best pool's `on-full` decides.
    fn queue(&mut self, class: &Class) -> Result<PoolIndex, PlanError> {
        let best = class.first_choice;
        let slot = self.placement.slot(best);
        if slot.is_some_and(|slot| slot.pool.on_full == OnFull::Queue) {
            self.queued.insert(best);
            let pool =
                slot.map(|slot| slot.pool.name.clone()).unwrap_or_default();
            self.notes.push(Note::Queued {
                pool,
                group: class.group.clone(),
            });
            return Ok(best);
        }
        let names = class.pools().filter_map(|pool| self.placement.slot(pool));
        let pools = names.map(|slot| slot.pool.name.clone()).collect();
        Err(PlanError::AllFleetsFull {
            group: class.group.clone(),
            pools: List(pools),
        })
    }

    /// Round one: every class gets a runner before any class gets a second.
    fn first_runners(&mut self) -> Result<(), PlanError> {
        for (at, class) in self.placement.classes.iter().enumerate() {
            let pool = match self.take(class) {
                Some(pool) => pool,
                None => self.queue(class)?,
            };
            if let Some(runners) = self.runners.get_mut(at) {
                runners.push(pool);
            }
            self.used
                .entry(class.group.clone())
                .and_modify(|n| *n = n.saturating_add(1))
                .or_insert(1);
        }
        Ok(())
    }

    /// Whether a class can take another runner.
    fn wants_more(&self, at: usize, class: &Class) -> bool {
        let have = self.runners.get(at).map_or(0, Vec::len);
        let used = self.used.get(&class.group).copied().unwrap_or(0);
        let want = self.want.get(&class.group).copied().unwrap_or(0);
        have < class.units.len()
            && used < want
            && class.pools().any(|pool| self.has_room(pool))
    }

    /// Planned time per runner of a class so far.
    fn per_runner(&self, at: usize, class: &Class) -> f64 {
        let have = self.runners.get(at).map_or(1, Vec::len);
        class.duration.to_f64()
            / f64::from(u32::try_from(have).unwrap_or(u32::MAX).max(1))
    }

    /// Round two: each further runner goes to the class with the most time per runner.
    fn more_runners(&mut self) {
        loop {
            let classes = self.placement.classes.iter().enumerate();
            let next = classes
                .filter(|(at, class)| self.wants_more(*at, class))
                .max_by(|(a, x), (b, y)| {
                    self.per_runner(*a, x)
                        .total_cmp(&self.per_runner(*b, y))
                        .then(b.cmp(a))
                });
            let Some((at, class)) = next else { return };
            let Some(pool) = self.take(class) else { return };
            if let Some(runners) = self.runners.get_mut(at) {
                runners.push(pool);
            }
            self.used
                .entry(class.group.clone())
                .and_modify(|n| *n = n.saturating_add(1))
                .or_insert(1);
        }
    }

    /// The finished placement.
    fn finish(self) -> PlacedRunners {
        let wanted = self
            .want
            .iter()
            .map(|(group, wanted)| {
                (
                    group.clone(),
                    RunnerCount(u16::try_from(*wanted).unwrap_or(u16::MAX)),
                )
            })
            .collect();
        PlacedRunners {
            names: self
                .placement
                .slots
                .iter()
                .map(|slot| slot.pool.name.clone())
                .collect(),
            groups: self
                .placement
                .classes
                .iter()
                .map(|class| class.group.clone())
                .collect(),
            runners: self.runners,
            wanted,
            queued: self.queued,
            notes: self.notes,
        }
    }
}

impl PlacedRunners {
    /// Every runner of every class.
    #[must_use]
    pub fn runners(&self) -> RunnerCount {
        let total = self.runners.iter().map(Vec::len).sum::<usize>();
        RunnerCount(u16::try_from(total).unwrap_or(u16::MAX))
    }

    /// Runners that come from one pool.
    #[must_use]
    pub fn runners_on(&self, pool: &PoolName) -> RunnerCount {
        let total = self
            .runners
            .iter()
            .flatten()
            .filter(|at| self.names.get(at.0) == Some(pool))
            .count();
        RunnerCount(u16::try_from(total).unwrap_or(u16::MAX))
    }

    /// Runners of each class, in class order.
    #[must_use]
    pub fn runners_per_class(&self) -> Vec<RunnerCount> {
        let count = |runners: &Vec<PoolIndex>| {
            RunnerCount(u16::try_from(runners.len()).unwrap_or(u16::MAX))
        };
        self.runners.iter().map(count).collect()
    }

    /// Runners of each job group.
    #[must_use]
    pub fn runners_per_group(&self) -> BTreeMap<JobGroup, RunnerCount> {
        let mut groups: BTreeMap<JobGroup, usize> = BTreeMap::new();
        for (group, runners) in self.groups.iter().zip(&self.runners) {
            groups
                .entry(group.clone())
                .and_modify(|n| *n = n.saturating_add(runners.len()))
                .or_insert(runners.len());
        }
        let count = |total: usize| {
            RunnerCount(u16::try_from(total).unwrap_or(u16::MAX))
        };
        groups
            .into_iter()
            .map(|(group, total)| (group, count(total)))
            .collect()
    }

    /// What each job group's formula wanted, within its cap.
    #[must_use]
    pub fn wanted(&self) -> &BTreeMap<JobGroup, RunnerCount> {
        &self.wanted
    }

    /// Whether a full fixed fleet was queued on.
    #[must_use]
    pub fn queues_on(&self, pool: &PoolName) -> bool {
        self.queued
            .iter()
            .any(|at| self.names.get(at.0) == Some(pool))
    }

    /// Whether the formula wanted more runners than the matrix holds.
    #[must_use]
    pub fn warns_that_the_matrix_is_full(&self) -> bool {
        self.notes
            .iter()
            .any(|note| matches!(note, Note::MatrixFull { .. }))
    }

    /// The warnings.
    #[must_use]
    pub fn notes(&self) -> &[Note] {
        &self.notes
    }
}

#[cfg(test)]
mod tests;
