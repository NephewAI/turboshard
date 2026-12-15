//! The [`FailureProbability`] type: a chance strictly between 0 and 1.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::InputText;

/// # Failure Probability
///
/// The chance that a task fails in a run, strictly between 0 and 1.
///
/// # Examples
///
/// ```
/// use turboshard_plan::FailureProbability;
///
/// assert!(FailureProbability::try_from(0.188).is_ok());
/// assert!(FailureProbability::try_from(1.0).is_err());
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    PartialOrd,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "f64", into = "f64")]
#[schemars(with = "f64")]
pub struct FailureProbability(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(1..=999)
            .map_gen(|n| f64::from(n) / 1000.0)
    )]
    pub(crate) f64,
);

/// # Invalid Failure Probability Error
///
/// The error for a failure rate that is not strictly between 0 and 1.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("failure rate `{0}` must be greater than 0 and less than 1")]
pub struct FailureProbabilityError(pub InputText);

impl TryFrom<f64> for FailureProbability {
    type Error = FailureProbabilityError;

    fn try_from(raw: f64) -> Result<Self, Self::Error> {
        (raw > 0.0 && raw < 1.0)
            .then_some(Self(raw))
            .ok_or_else(|| FailureProbabilityError(raw.to_string().into()))
    }
}

impl From<FailureProbability> for f64 {
    fn from(probability: FailureProbability) -> Self {
        probability.0
    }
}

impl Default for FailureProbability {
    fn default() -> Self {
        Self(0.001)
    }
}

impl FailureProbability {
    /// Returns whether a task of this duration and chance of failing costs
    /// `bar` or more of runner time per failure.
    pub(super) fn is_cost_at_least(
        self,
        duration: Duration,
        bar: Duration,
    ) -> bool {
        duration.as_secs_f64() / self.0 >= bar.as_secs_f64()
    }
}
