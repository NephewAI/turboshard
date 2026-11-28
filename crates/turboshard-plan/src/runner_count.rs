//! How many runners a job group wants, from plan.jq's formula.

use std::ops::RangeInclusive;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::max::{MATRIX_LIMIT, MaxRunners};
use crate::profile::TaskConcurrency;
use crate::time::DurationMillis;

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

/// The slot one runner fills, in milliseconds, before widening (ADR 0222).
const SLOT_MILLISECONDS: u128 = 120_000;

/// Widening is `(32 + slots) / 40`, held from 40 to 54: 1 to 1.35.
const WIDEN: RangeInclusive<u128> = 40..=54;

impl RunnerCount {
    /// A count of shards, held to what the type holds.
    pub(crate) fn from_shards(total: usize) -> Self {
        Self(u16::try_from(total).unwrap_or(u16::MAX))
    }

    /// Fits the planned time into slots, then widens past eight (ADR 0228).
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{DurationMillis, RunnerCount, TaskConcurrency};
    ///
    /// let wanted = |ms| {
    ///     let planned = DurationMillis(ms);
    ///     let concurrency = TaskConcurrency::default();
    ///     RunnerCount::fit_to_cap(planned, concurrency, None)
    /// };
    /// assert_eq!(wanted(2_031_000), RunnerCount(11));
    /// assert_eq!(wanted(9_000_000), RunnerCount(40));
    /// ```
    ///
    /// Widening on the rounded-up fit dips once: a second more, a runner fewer.
    ///
    /// ```
    /// use turboshard_plan::{DurationMillis, RunnerCount, TaskConcurrency};
    ///
    /// let wanted = |ms| {
    ///     let planned = DurationMillis(ms);
    ///     let concurrency = TaskConcurrency::default();
    ///     RunnerCount::fit_to_cap(planned, concurrency, None)
    /// };
    /// assert_eq!(wanted(2_352_000), RunnerCount(13));
    /// assert_eq!(wanted(2_353_000), RunnerCount(12));
    /// ```
    #[must_use]
    pub fn fit_to_cap(
        planned: DurationMillis,
        concurrency: TaskConcurrency,
        cap: Option<MaxRunners>,
    ) -> Self {
        let cap = cap.unwrap_or(MATRIX_LIMIT).as_count();
        Self(Self::from_formula(planned, concurrency).0.min(cap))
    }

    /// What the formula wants with no cap at all, even past GitHub's limit.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{DurationMillis, RunnerCount, TaskConcurrency};
    ///
    /// let planned = DurationMillis(70_000_000);
    /// let two = TaskConcurrency::default();
    /// let formula = RunnerCount::from_formula(planned, two);
    /// assert!(formula > RunnerCount(256));
    /// ```
    #[must_use]
    pub fn from_formula(
        planned: DurationMillis,
        concurrency: TaskConcurrency,
    ) -> Self {
        let time = u128::from(planned.0);
        let slot = Self::slot_millis(concurrency);
        let slots = time.div_ceil(slot);
        let widen =
            slots.saturating_add(32).clamp(*WIDEN.start(), *WIDEN.end());
        let wanted =
            time.saturating_mul(40).div_ceil(widen.saturating_mul(slot));
        Self(u16::try_from(wanted).unwrap_or(u16::MAX).max(1))
    }

    /// Whether the formula wants more runners than GitHub's matrix holds.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_plan::{DurationMillis, RunnerCount, TaskConcurrency};
    ///
    /// let two = TaskConcurrency::default();
    /// let over = |ms| RunnerCount::exceeds_matrix(DurationMillis(ms), two);
    /// assert!(over(70_000_000));
    /// assert!(!over(9_000_000));
    /// ```
    #[must_use]
    pub fn exceeds_matrix(
        planned: DurationMillis,
        concurrency: TaskConcurrency,
    ) -> bool {
        Self::from_formula(planned, concurrency).0 > MATRIX_LIMIT.as_count()
    }

    /// One runner's slot in milliseconds; two shared tasks count at 0.7.
    fn slot_millis(concurrency: TaskConcurrency) -> u128 {
        let each = SLOT_MILLISECONDS
            .saturating_mul(u128::from(concurrency.as_number().get()));
        if concurrency.as_number().get() == 2 {
            each.saturating_mul(7).div_euclid(10)
        } else {
            each
        }
    }
}

#[cfg(test)]
mod tests;
