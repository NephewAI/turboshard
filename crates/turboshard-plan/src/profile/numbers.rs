//! The numbers of a shard profile, each checked to be above zero.

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A profile number that must be above zero.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("must be above zero, got 0")]
pub struct NotPositive;

/// A profile speed that must be a finite number above zero.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("speed must be a finite number above zero, got {0}")]
pub struct BadSpeed(pub f64);

/// Vcpus of one runner of the pool.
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
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "u16")]
#[serde(into = "u16")]
#[schemars(extend("minimum" = 1))]
pub struct Cpus(#[generator(1..=64u16)] pub u16);

/// Gigabytes of memory per vcpu.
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
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "u16")]
#[serde(into = "u16")]
#[schemars(extend("minimum" = 1))]
pub struct RamPerCpu(#[generator(1..=16u16)] pub u16);

/// Tasks one runner runs at once: turbo's `--concurrency`.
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
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "u8")]
#[serde(into = "u8")]
#[schemars(extend("minimum" = 1))]
pub struct Concurrency(#[generator(1..=8u8)] pub u8);

/// Relative speed: 2.0 plans the pool's work at half the time.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "f64")]
#[serde(into = "f64")]
#[schemars(extend("exclusiveMinimum" = 0))]
pub struct Speed(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(1..=400)
            .map_gen(|n| f64::from(n) / 100.0)
    )]
    pub f64,
);

/// Implements the checked conversions of a number that must be above zero.
macro_rules! positive {
    ($ty:ident, $int:ty) => {
        impl TryFrom<$int> for $ty {
            type Error = NotPositive;

            fn try_from(value: $int) -> Result<Self, Self::Error> {
                (value > 0).then_some(Self(value)).ok_or(NotPositive)
            }
        }

        impl From<$ty> for $int {
            fn from(value: $ty) -> Self {
                value.0
            }
        }
    };
}

positive!(Cpus, u16);
positive!(RamPerCpu, u16);
positive!(Concurrency, u8);

impl TryFrom<f64> for Speed {
    type Error = BadSpeed;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        (value.is_finite() && value > 0.0)
            .then_some(Self(value))
            .ok_or(BadSpeed(value))
    }
}

impl From<Speed> for f64 {
    fn from(speed: Speed) -> Self {
        speed.0
    }
}
