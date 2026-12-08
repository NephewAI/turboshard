//! The [`MaxRunners`] cap on how many runners one run may start in a job group.

use std::fmt;
use std::num::NonZeroU16;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::names::InputText;

/// The most runners a matrix can hold, which is also the highest allowed max.
pub const MATRIX_LIMIT: MaxRunners =
    MaxRunners(NonZeroU16::MIN.saturating_add(255));

/// # Runner Cap
///
/// The most runners one run may start in a job group, from 1 to 256. It comes
/// from the `max` action input or the config.
///
/// # Examples
///
/// ```
/// use turboshard_plan::MaxRunners;
///
/// assert!("48".parse::<MaxRunners>().is_ok());
/// assert!("unlimited".parse::<MaxRunners>().is_err());
/// assert_eq!("0".parse::<MaxRunners>().unwrap_err().to_string(),
///     "max must be a whole number from 1 to 256, got 0");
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
pub struct MaxRunners(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..256)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    #[schemars(range(min = 1, max = 256))]
    NonZeroU16,
);

/// # Invalid Runner Cap Error
///
/// The error for a max that is not a whole number from 1 to 256.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("max must be a whole number from 1 to 256, got {raw}")]
pub struct MaxError {
    /// The text that the user wrote.
    pub raw: InputText,
}

impl MaxRunners {
    /// The lowest cap, which is one runner.
    pub const MIN: Self = Self(NonZeroU16::MIN);
}

impl From<MaxRunners> for u16 {
    fn from(max: MaxRunners) -> Self {
        max.0.get()
    }
}

impl TryFrom<u16> for MaxRunners {
    type Error = MaxError;

    fn try_from(number: u16) -> Result<Self, Self::Error> {
        NonZeroU16::new(number)
            .filter(|n| *n <= MATRIX_LIMIT.0)
            .map(MaxRunners)
            .ok_or_else(|| MaxError {
                raw: InputText::from(number.to_string().as_str()),
            })
    }
}

impl FromStr for MaxRunners {
    type Err = MaxError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.parse::<u16>()
            .ok()
            .and_then(|number| Self::try_from(number).ok())
            .ok_or_else(|| MaxError {
                raw: InputText::from(raw),
            })
    }
}

impl fmt::Display for MaxRunners {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<'de> Deserialize<'de> for MaxRunners {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Self::try_from(u16::deserialize(de)?).map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod max_tests;
