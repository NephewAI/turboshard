//! The [`PairSpeed`] of two tasks that run at once on one runner.

use std::num::NonZeroU8;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

/// # Pair Speed
///
/// The percentage of its solo speed that each of two tasks keeps while they run
/// at once on one runner, from 1 to 100. It is the `pair-speed` key of a pool's
/// `shard`, applies only at a concurrency of 2, and defaults to 70.
///
/// # Examples
///
/// ```
/// use turboshard_plan::PairSpeed;
///
/// assert_eq!(u8::from(PairSpeed::default()), 70);
/// assert!(serde_json::from_str::<PairSpeed>("80").is_ok());
/// assert!(serde_json::from_str::<PairSpeed>("101").is_err());
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct PairSpeed(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..100)
            .map_gen(|n| NonZeroU8::MIN.saturating_add(n))
    )]
    #[schemars(range(min = 1, max = 100))]
    NonZeroU8,
);

/// # Invalid Pair Speed Error
///
/// The error for a pair speed outside 1 to 100 percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("pair-speed must be a whole number of percent from 1 to 100, got {0}")]
pub struct PairSpeedError(pub u8);

impl Default for PairSpeed {
    fn default() -> Self {
        Self(NonZeroU8::MIN.saturating_add(69))
    }
}

impl From<PairSpeed> for u8 {
    fn from(speed: PairSpeed) -> Self {
        speed.0.get()
    }
}

impl TryFrom<u8> for PairSpeed {
    type Error = PairSpeedError;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        NonZeroU8::new(percent)
            .filter(|n| n.get() <= 100)
            .map(Self)
            .ok_or(PairSpeedError(percent))
    }
}

impl<'de> Deserialize<'de> for PairSpeed {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Self::try_from(u8::deserialize(de)?).map_err(de::Error::custom)
    }
}
