//! The [`MaxBatchMembers`] cap on how many tasks one batch holds.

use std::num::NonZeroU16;

use bolero_generator::{TypeGenerator, ValueGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::names::InputText;

/// The highest cap a batch may have.
const LIMIT: u16 = 256;

/// # Batch Size Cap
///
/// The most tasks one batch holds, from 1 to 256. A batch of one runs like the
/// task alone.
///
/// # Examples
///
/// ```
/// use turboshard_plan::MaxBatchMembers;
///
/// assert!(MaxBatchMembers::try_from(40).is_ok());
/// assert!(MaxBatchMembers::try_from(0).is_err());
/// assert_eq!(u16::from(MaxBatchMembers::default()), 16);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct MaxBatchMembers(
    #[generator(
        produce::<u16>()
            .with()
            .bounds(0..LIMIT)
            .map_gen(|n| NonZeroU16::MIN.saturating_add(n))
    )]
    #[schemars(range(min = 1, max = 256))]
    NonZeroU16,
);

/// # Invalid Batch Size Error
///
/// The error for a batch size that is not a whole number from 1 to 256.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("max-members must be a whole number from 1 to 256, got {0}")]
pub struct BatchSizeError(pub InputText);

impl TryFrom<u16> for MaxBatchMembers {
    type Error = BatchSizeError;

    fn try_from(number: u16) -> Result<Self, Self::Error> {
        NonZeroU16::new(number)
            .filter(|n| n.get() <= LIMIT)
            .map(Self)
            .ok_or_else(|| BatchSizeError(number.to_string().into()))
    }
}

impl From<MaxBatchMembers> for u16 {
    fn from(max: MaxBatchMembers) -> Self {
        max.0.get()
    }
}

impl Default for MaxBatchMembers {
    fn default() -> Self {
        Self(NonZeroU16::MIN.saturating_add(15))
    }
}

impl<'de> Deserialize<'de> for MaxBatchMembers {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        Self::try_from(u16::deserialize(de)?).map_err(de::Error::custom)
    }
}
