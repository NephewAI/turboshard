//! The [`SharedSpeed`] of tasks that run at once on one runner.

use std::num::NonZeroU8;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

/// # Shared Speed
///
/// The percentage of its solo speed that a task keeps while its runner runs as
/// many tasks at once as the pool's `concurrency`, from 1 to 100. It is the
/// `shared-speed` key of a pool's `shard`, says nothing at a concurrency of 1,
/// and defaults to 70.
///
/// # Examples
///
/// ```
/// use turboshard_plan::SharedSpeed;
///
/// assert_eq!(u8::from(SharedSpeed::default()), 70);
/// assert!(serde_json::from_str::<SharedSpeed>("80").is_ok());
/// assert!(serde_json::from_str::<SharedSpeed>("101").is_err());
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
pub struct SharedSpeed(
    #[generator(
        produce::<u8>()
            .with()
            .bounds(0..100)
            .map_gen(|n| NonZeroU8::MIN.saturating_add(n))
    )]
    #[schemars(range(min = 1, max = 100))]
    NonZeroU8,
);

/// # Invalid Shared Speed Error
///
/// The error for a shared speed outside 1 to 100 percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error(
    "shared-speed must be a whole number of percent from 1 to 100, got {0}"
)]
pub struct SharedSpeedError(pub u8);

impl Default for SharedSpeed {
    fn default() -> Self {
        Self(NonZeroU8::MIN.saturating_add(69))
    }
}

impl From<SharedSpeed> for u8 {
    fn from(speed: SharedSpeed) -> Self {
        speed.0.get()
    }
}

impl TryFrom<u8> for SharedSpeed {
    type Error = SharedSpeedError;

    fn try_from(percent: u8) -> Result<Self, Self::Error> {
        NonZeroU8::new(percent)
            .filter(|n| n.get() <= 100)
            .map(Self)
            .ok_or(SharedSpeedError(percent))
    }
}

impl<'de> Deserialize<'de> for SharedSpeed {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Self::try_from(u8::deserialize(de)?).map_err(de::Error::custom)
    }
}
