//! The most runners one run may start in a job group.

use std::fmt;
use std::num::NonZeroU16;
use std::str::FromStr;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::names::InputText;

/// GitHub's matrix limit, and the highest max.
pub const MATRIX_LIMIT: MaxRunners =
    MaxRunners(NonZeroU16::MIN.saturating_add(255));

/// The most runners one run may start in a job group, from 1 to 256.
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

/// A max that isn't a whole number from 1 to 256.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("max must be a whole number from 1 to 256, got {raw}")]
pub struct MaxError {
    /// What was written.
    pub raw: InputText,
}

/// The ways a max is written: a YAML number or a string from Pkl.
#[derive(Deserialize)]
#[serde(untagged)]
enum MaxText {
    /// A whole number.
    Whole(u64),
    /// A negative number.
    Negative(i64),
    /// A fraction.
    Fraction(f64),
    /// Text.
    Text(String),
}

impl MaxRunners {
    /// The lowest max, one runner.
    pub const MIN: Self = Self(NonZeroU16::MIN);

    /// The cap as a plain count.
    #[must_use]
    pub(crate) const fn as_count(self) -> u16 {
        self.0.get()
    }
}

impl FromStr for MaxRunners {
    type Err = MaxError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.parse::<NonZeroU16>()
            .ok()
            .filter(|n| *n <= MATRIX_LIMIT.0)
            .map(MaxRunners)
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
        let text = match MaxText::deserialize(de)? {
            MaxText::Whole(n) => n.to_string(),
            MaxText::Negative(n) => n.to_string(),
            MaxText::Fraction(n) => n.to_string(),
            MaxText::Text(text) => text,
        };
        text.parse().map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
