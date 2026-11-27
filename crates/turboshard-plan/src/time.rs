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
pub struct Milliseconds(#[generator(0..600_000u64)] pub u64);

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
pub struct Seconds(#[generator(0..3_600u32)] pub u32);

impl Add for Milliseconds {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl Sum for Milliseconds {
    fn sum<I: Iterator<Item = Self>>(times: I) -> Self {
        times.fold(Self(0), Add::add)
    }
}

impl Milliseconds {
    /// The time as a float, for dividing by a rate.
    pub(crate) fn to_f64(self) -> f64 {
        u32::try_from(self.0).map_or(f64::from(u32::MAX), f64::from)
    }
}

impl Milliseconds {
    /// The sum of two times, held to what the type holds.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl From<Seconds> for Milliseconds {
    fn from(seconds: Seconds) -> Self {
        Self(u64::from(seconds.0).saturating_mul(1000))
    }
}

impl From<Milliseconds> for Seconds {
    /// Rounds up, so a task that takes any time plans as at least a second.
    fn from(time: Milliseconds) -> Self {
        Self(u32::try_from(time.0.div_ceil(1000)).unwrap_or(u32::MAX))
    }
}
