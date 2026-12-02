//! A pool's relative speed, checked to be a finite number above zero.

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A profile speed that must be a finite number above zero.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("speed must be a finite number above zero, got {0}")]
pub struct BadSpeedError(pub f64);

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
pub struct RunnerSpeed(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(1..=400)
            .map_gen(|n| f64::from(n) / 100.0)
    )]
    f64,
);

impl RunnerSpeed {
    /// Normal speed.
    pub const ONE: Self = Self(1.0);

    /// The speed as a factor.
    pub(crate) const fn as_factor(self) -> f64 {
        self.0
    }
}

impl Default for RunnerSpeed {
    fn default() -> Self {
        Self::ONE
    }
}

impl TryFrom<f64> for RunnerSpeed {
    type Error = BadSpeedError;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        (value.is_finite() && value > 0.0)
            .then_some(Self(value))
            .ok_or(BadSpeedError(value))
    }
}

impl From<RunnerSpeed> for f64 {
    fn from(speed: RunnerSpeed) -> Self {
        speed.0
    }
}
