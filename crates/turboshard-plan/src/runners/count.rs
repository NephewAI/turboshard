//! How many runners a job group wants, from plan.jq's formula.

use std::ops::RangeInclusive;
use std::time::Duration;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::runners::max::MATRIX_LIMIT;
use crate::runners::profile::TaskConcurrency;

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
    /// Fits the planned time into slots, then widens past eight (ADR 0228).
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, TaskConcurrency};
    ///
    /// let wanted = |ms| {
    ///     let planned = Duration::from_millis(ms);
    ///     let concurrency = TaskConcurrency::default();
    ///     RunnerCount::from_formula(planned, concurrency)
    /// };
    /// assert_eq!(wanted(2_031_000), RunnerCount(11));
    /// assert_eq!(wanted(9_000_000), RunnerCount(40));
    /// assert!(wanted(70_000_000) > RunnerCount(256));
    /// ```
    ///
    /// Widening on the rounded-up fit dips once: a second more, a runner fewer.
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, TaskConcurrency};
    ///
    /// let wanted = |ms| {
    ///     let planned = Duration::from_millis(ms);
    ///     let concurrency = TaskConcurrency::default();
    ///     RunnerCount::from_formula(planned, concurrency)
    /// };
    /// assert_eq!(wanted(2_352_000), RunnerCount(13));
    /// assert_eq!(wanted(2_353_000), RunnerCount(12));
    /// ```
    #[must_use]
    pub fn from_formula(
        planned: Duration,
        concurrency: TaskConcurrency,
    ) -> Self {
        let time = planned.as_millis();
        let slot = Self::measure_slot_millis(concurrency);
        let slots = time.div_ceil(slot);
        let widen =
            slots.saturating_add(32).clamp(*WIDEN.start(), *WIDEN.end());
        let wanted =
            time.saturating_mul(40).div_ceil(widen.saturating_mul(slot));
        Self(u16::try_from(wanted).unwrap_or(u16::MAX).max(1))
    }

    /// Whether this is more runners than GitHub's matrix holds.
    #[must_use]
    pub(crate) fn exceeds_matrix(self) -> bool {
        self.0 > u16::from(MATRIX_LIMIT)
    }

    /// One runner's slot in milliseconds; two shared tasks count at 0.7.
    fn measure_slot_millis(concurrency: TaskConcurrency) -> u128 {
        let each =
            SLOT_MILLISECONDS.saturating_mul(u128::from(u8::from(concurrency)));
        if u8::from(concurrency) == 2 {
            each.saturating_mul(7).div_euclid(10)
        } else {
            each
        }
    }
}

impl From<usize> for RunnerCount {
    /// A count of shards, held to what the type holds.
    fn from(total: usize) -> Self {
        Self(u16::try_from(total).unwrap_or(u16::MAX))
    }
}

#[cfg(test)]
mod tests;
