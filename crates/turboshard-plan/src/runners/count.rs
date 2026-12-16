//! The runner-count formula that turns a group's planned time into the number
//! of runners it wants.

use std::ops::RangeInclusive;
use std::time::Duration;

use bolero_generator::TypeGenerator;
use serde::Serialize;

use crate::runners::max::MATRIX_LIMIT;
use crate::runners::profile::ShardProfile;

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
    /// Scales the planned time by the pool's time factor, fits it into slots of
    /// two minutes per concurrent task, which the pair speed shortens at a
    /// concurrency of 2, then widens the
    /// count once there are more than eight slots. The result is at least one
    /// runner.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, ShardProfile};
    ///
    /// let wanted = |ms| {
    ///     let planned = Duration::from_millis(ms);
    ///     RunnerCount::from_formula(planned, &ShardProfile::default())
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
    /// use turboshard_plan::{RunnerCount, ShardProfile};
    ///
    /// let wanted = |ms| {
    ///     let planned = Duration::from_millis(ms);
    ///     RunnerCount::from_formula(planned, &ShardProfile::default())
    /// };
    /// assert_eq!(wanted(2_352_000), RunnerCount(13));
    /// assert_eq!(wanted(2_353_000), RunnerCount(12));
    /// ```
    ///
    /// A time factor of 2 wants as many runners as twice the planned time does
    /// at a factor of 1.
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, ShardProfile};
    ///
    /// let slow: ShardProfile =
    ///     serde_json::from_str(r#"{"time-factor": 2}"#).unwrap();
    /// let planned = Duration::from_secs(1_000);
    /// let wanted = RunnerCount::from_formula(planned, &slow);
    /// let twice = Duration::from_secs(2_000);
    /// let same = RunnerCount::from_formula(twice, &ShardProfile::default());
    /// assert_eq!(wanted, same);
    /// ```
    ///
    /// A pair speed of 80 percent fits the same time in fewer runners.
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, ShardProfile};
    ///
    /// let planned = Duration::from_secs(2_031);
    /// let shard: ShardProfile =
    ///     serde_json::from_str(r#"{"pair-speed": 80}"#).unwrap();
    /// let wanted = RunnerCount::from_formula(planned, &shard);
    /// assert_eq!(wanted, RunnerCount(10));
    /// ```
    #[must_use]
    pub fn from_formula(planned: Duration, shard: &ShardProfile) -> Self {
        let time = shard.time_factor.scale_duration(planned).as_millis();
        let slot = Self::measure_slot_millis(*shard);
        let slots = time.div_ceil(slot);
        let widen =
            slots.saturating_add(32).clamp(*WIDEN.start(), *WIDEN.end());
        let wanted =
            time.saturating_mul(40).div_ceil(widen.saturating_mul(slot));
        Self(u16::try_from(wanted).unwrap_or(u16::MAX).max(1))
    }

    /// # Runner Count Within The Work
    ///
    /// Holds the count to the planned time, scaled by the pool's time factor,
    /// divided by the least time one runner should get, and to at least one. A
    /// zero minimum holds nothing.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::time::Duration;
    /// use turboshard_plan::{RunnerCount, ShardProfile};
    ///
    /// let shard = ShardProfile::default();
    /// let planned = Duration::from_secs(1_000);
    /// let few = Duration::from_secs(300);
    /// let wide = RunnerCount(32);
    /// assert_eq!(wide.limit_by_work(planned, &shard, few), RunnerCount(3));
    /// let tiny = Duration::from_secs(100);
    /// assert_eq!(wide.limit_by_work(tiny, &shard, few), RunnerCount(1));
    /// let none = Duration::ZERO;
    /// assert_eq!(wide.limit_by_work(planned, &shard, none), wide);
    /// ```
    #[must_use]
    pub fn limit_by_work(
        self,
        planned: Duration,
        shard: &ShardProfile,
        minimum: Duration,
    ) -> Self {
        let time = shard.time_factor.scale_duration(planned).as_millis();
        let held = time.checked_div(minimum.as_millis());
        let most = held
            .map_or(u16::MAX, |n| u16::try_from(n).unwrap_or(u16::MAX).max(1));
        Self(self.0.min(most))
    }

    /// Returns whether this is more runners than GitHub's matrix holds.
    #[must_use]
    pub(crate) fn exceeds_matrix(self) -> bool {
        self.0 > u16::from(MATRIX_LIMIT)
    }

    /// Returns one runner's slot in milliseconds, which is the pair speed's
    /// share of the full slot for two tasks.
    fn measure_slot_millis(shard: ShardProfile) -> u128 {
        let lanes = u8::from(shard.concurrency);
        let each = SLOT_MILLISECONDS.saturating_mul(u128::from(lanes));
        if lanes == 2 {
            each.saturating_mul(u128::from(u8::from(shard.pair_speed)))
                .div_euclid(100)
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
