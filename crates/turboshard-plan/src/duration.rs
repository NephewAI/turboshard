//! Whole milliseconds and whole seconds, the planner's units of time.

use std::iter::Sum;
use std::ops::Add;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Planned time in whole milliseconds.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct DurationMillis(#[generator(0..600_000u64)] pub u64);

/// A time in whole seconds, as the config writes it.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct DurationSeconds(#[generator(0..3_600u32)] pub u32);

impl Add for DurationMillis {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        self.saturating_plus(other)
    }
}

impl Sum for DurationMillis {
    fn sum<I: Iterator<Item = Self>>(times: I) -> Self {
        times.fold(Self(0), Add::add)
    }
}

impl DurationMillis {
    /// The sum of two times, held to what the type holds.
    #[must_use]
    pub(crate) fn saturating_plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl DurationMillis {
    /// This total over `count` times, rounded; zero over none.
    pub(crate) fn average_over(self, count: usize) -> Self {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        let half = count.checked_div(2).unwrap_or(0);
        Self(self.0.saturating_add(half).checked_div(count).unwrap_or(0))
    }
}

impl From<DurationSeconds> for DurationMillis {
    fn from(seconds: DurationSeconds) -> Self {
        Self(u64::from(seconds.0).saturating_mul(1000))
    }
}

impl From<DurationMillis> for DurationSeconds {
    /// Rounds up, so a task that takes any time plans as at least a second.
    fn from(time: DurationMillis) -> Self {
        Self(u32::try_from(time.0.div_ceil(1000)).unwrap_or(u32::MAX))
    }
}

impl From<DurationMillis> for f64 {
    /// The time as a float, held to what a `u32` holds.
    fn from(time: DurationMillis) -> Self {
        u32::try_from(time.0).map_or(Self::from(u32::MAX), Self::from)
    }
}
