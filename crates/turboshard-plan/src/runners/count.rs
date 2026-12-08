//! The runner-count formula that turns a group's planned time into the number
//! of runners it wants.

use std::ops::RangeInclusive;
use std::time::Duration;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::runners::max::MATRIX_LIMIT;
use crate::runners::profile::TaskConcurrency;

/// # Wanted Runner Count
///
/// The number of runners that a job group wants. It can exceed GitHub's matrix
/// limit, and the planner then caps it.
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

/// The time one concurrent task fills as a slot, in milliseconds, before the
/// count widens.
const SLOT_MILLISECONDS: u128 = 120_000;

/// The widening percentage `(32 + slots) / 40` held between 40 and 54, which is
/// 1 to 1.35 times.
const WIDEN: RangeInclusive<u128> = 40..=54;

impl RunnerCount {
    /// # Runner Count Formula
    ///
    /// Fits the planned time into slots of two minutes per concurrent task,
    /// then widens the count once there are more than eight slots. The result
    /// is at least one runner.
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

    /// Returns whether this is more runners than GitHub's matrix holds.
    #[must_use]
    pub(crate) fn exceeds_matrix(self) -> bool {
        self.0 > u16::from(MATRIX_LIMIT)
    }

    /// Returns one runner's slot in milliseconds, which is 70 percent of the
    /// full slot for two tasks.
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
    /// Converts a number of shards, capped at the largest value the type holds.
    fn from(total: usize) -> Self {
        Self(u16::try_from(total).unwrap_or(u16::MAX))
    }
}

#[cfg(test)]
mod count_tests;
