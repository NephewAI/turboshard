//! The most runners one run may start in a job group.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::names::InputText;

/// The lowest max.
const LOWEST: u16 = 1;

/// GitHub's matrix limit, and the highest max.
pub const MATRIX_LIMIT: Max = Max(256);

/// The most runners one run may start in a job group, from 1 to 256.
///
/// # Examples
///
/// ```
/// use turboshard_plan::Max;
///
/// assert!("48".parse::<Max>().is_ok());
/// assert!("unlimited".parse::<Max>().is_err());
/// assert_eq!("0".parse::<Max>().unwrap_err().to_string(),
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
pub struct Max(
    #[generator(1..=256u16)]
    #[schemars(range(min = 1, max = 256))]
    pub u16,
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

impl Max {
    /// The cap as a plain count, held to the allowed range.
    pub(crate) fn runners(self) -> u16 {
        self.0.clamp(LOWEST, MATRIX_LIMIT.0)
    }
}

impl FromStr for Max {
    type Err = MaxError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.parse::<u16>()
            .ok()
            .filter(|n| (LOWEST..=MATRIX_LIMIT.0).contains(n))
            .map(Max)
            .ok_or_else(|| MaxError {
                raw: InputText::from(raw),
            })
    }
}

impl fmt::Display for Max {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl<'de> Deserialize<'de> for Max {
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
