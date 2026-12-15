//! The [`TimeFactor`] of a pool: how long a task takes there compared to the
//! reference runner.

use std::ops::RangeInclusive;
use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

/// The factors a pool may set: from a tenth to ten times as slow.
const ALLOWED: RangeInclusive<f64> = 0.1..=10.0;

/// # Time Factor
///
/// How many times a recorded task duration a task takes on this pool, from 0.1
/// to 10. Recorded durations are in seconds of the reference runner, so 1.3
/// means that a task that took 100 seconds there takes 130 seconds here. It is
/// the `time-factor` key of a pool's `shard` and defaults to 1.0.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use turboshard_plan::TimeFactor;
///
/// let slower: TimeFactor = serde_json::from_str("1.5").unwrap();
/// let ten = Duration::from_secs(10);
/// assert_eq!(slower.scale_duration(ten), Duration::from_secs(15));
/// assert!(serde_json::from_str::<TimeFactor>("0").is_err());
/// assert!(serde_json::from_str::<TimeFactor>("11").is_err());
/// ```
#[derive(
    Debug, Clone, Copy, PartialEq, Serialize, JsonSchema, TypeGenerator,
)]
#[serde(transparent)]
pub struct TimeFactor(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(1..=40)
            .map_gen(|quarters| f64::from(quarters) / 4.0)
    )]
    #[schemars(range(min = 0.1, max = 10.0))]
    f64,
);

/// # Invalid Time Factor Error
///
/// The error for a time factor outside 0.1 to 10, or one that is not a number.
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[error("time-factor must be a number from 0.1 to 10, got {0}")]
pub struct TimeFactorError(pub f64);

impl TimeFactor {
    /// # Scale To This Pool
    ///
    /// Returns the time a task of this reference duration takes on the pool,
    /// stopping at the largest `Duration`.
    #[must_use]
    pub fn scale_duration(self, reference: Duration) -> Duration {
        let seconds = reference.as_secs_f64() * self.0;
        Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
    }

    /// # Scale To The Reference Runner
    ///
    /// Returns the reference runner's time for a task that took this long on
    /// the pool, which undoes [`TimeFactor::scale_duration`].
    #[must_use]
    pub fn normalize_duration(self, measured: Duration) -> Duration {
        let seconds = measured.as_secs_f64() / self.0;
        Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX)
    }
}

impl Default for TimeFactor {
    fn default() -> Self {
        Self(1.0)
    }
}

impl From<TimeFactor> for f64 {
    fn from(factor: TimeFactor) -> Self {
        factor.0
    }
}

impl TryFrom<f64> for TimeFactor {
    type Error = TimeFactorError;

    fn try_from(factor: f64) -> Result<Self, Self::Error> {
        ALLOWED
            .contains(&factor)
            .then_some(Self(factor))
            .ok_or(TimeFactorError(factor))
    }
}

impl<'de> Deserialize<'de> for TimeFactor {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Self::try_from(f64::deserialize(de)?).map_err(de::Error::custom)
    }
}
