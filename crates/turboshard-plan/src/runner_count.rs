//! How many runners a job group wants, from plan.jq's formula.

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::max::{MATRIX_LIMIT, Max};
use crate::profile::Concurrency;

/// Planned task time of one job group, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
pub struct GroupMilliseconds(#[generator(0..200_000_000u32)] pub u32);

/// Runners a job group wants.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct RunnerCount(#[generator(0..300u16)] pub u16);

/// The slot one runner fills, in seconds, before widening (ADR 0222).
const SLOT_SECONDS: f64 = 120.0;

impl RunnerCount {
    /// A count of shards, held to what the type holds.
    pub(crate) fn of(total: usize) -> Self {
        Self(u16::try_from(total).unwrap_or(u16::MAX))
    }

    /// Fits the planned time into slots, then widens past eight (ADR 0228).
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Concurrency, GroupMilliseconds, RunnerCount};
    ///
    /// let wanted = |ms| {
    ///     RunnerCount::wanted(GroupMilliseconds(ms), Concurrency(2), None)
    /// };
    /// assert_eq!(wanted(2_031_000), RunnerCount(11));
    /// assert_eq!(wanted(9_000_000), RunnerCount(40));
    /// ```
    ///
    /// Widening on the rounded-up fit dips once: a second more, a runner fewer.
    ///
    /// ```
    /// use turboshard_plan::{Concurrency, GroupMilliseconds, RunnerCount};
    ///
    /// let wanted = |ms| {
    ///     RunnerCount::wanted(GroupMilliseconds(ms), Concurrency(2), None)
    /// };
    /// assert_eq!(wanted(2_352_000), RunnerCount(13));
    /// assert_eq!(wanted(2_353_000), RunnerCount(12));
    /// ```
    #[must_use]
    pub fn wanted(
        planned: GroupMilliseconds,
        concurrency: Concurrency,
        cap: Option<Max>,
    ) -> Self {
        let cap = cap.unwrap_or(MATRIX_LIMIT).runners();
        Self(Self::search(planned, concurrency, cap).unwrap_or(cap))
    }

    /// What the formula wants with no cap at all, even past GitHub's limit.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Concurrency, GroupMilliseconds, RunnerCount};
    ///
    /// let planned = GroupMilliseconds(70_000_000);
    /// let formula = RunnerCount::formula(planned, Concurrency(2));
    /// assert!(formula > RunnerCount(256));
    /// ```
    #[must_use]
    pub fn formula(
        planned: GroupMilliseconds,
        concurrency: Concurrency,
    ) -> Self {
        Self(Self::search(planned, concurrency, u16::MAX).unwrap_or(u16::MAX))
    }

    /// Whether the formula wants more runners than GitHub's matrix holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{Concurrency, GroupMilliseconds, RunnerCount};
    ///
    /// let over = |ms| {
    ///     RunnerCount::exceeds_matrix(GroupMilliseconds(ms), Concurrency(2))
    /// };
    /// assert!(over(70_000_000));
    /// assert!(!over(9_000_000));
    /// ```
    #[must_use]
    pub fn exceeds_matrix(
        planned: GroupMilliseconds,
        concurrency: Concurrency,
    ) -> bool {
        Self::formula(planned, concurrency).0 > MATRIX_LIMIT.0
    }

    /// The fewest runners up to `cap` whose widened slots hold the time.
    fn search(
        planned: GroupMilliseconds,
        concurrency: Concurrency,
        cap: u16,
    ) -> Option<u16> {
        let fit = Self::slots(planned, concurrency);
        let widen = Self::widen(fit);
        (1..=cap).find(|n| f64::from(*n) * widen >= fit)
    }

    /// The factor each runner past eight gains: 2.5% more, up to 1.35 times.
    fn widen(fit: f64) -> f64 {
        (1.0 + (fit.ceil() - 8.0) * 0.025).clamp(1.0, 1.35)
    }

    /// Planned time over one runner's slot; two shared tasks count at 0.7.
    fn slots(planned: GroupMilliseconds, concurrency: Concurrency) -> f64 {
        let share = if concurrency.0 == 2 { 0.7 } else { 1.0 };
        let seconds = f64::from(planned.0) / 1000.0;
        seconds / (SLOT_SECONDS * f64::from(concurrency.0.max(1)) * share)
    }
}

#[cfg(test)]
mod tests;
