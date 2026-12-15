//! The [`RateKey`] type: what a failure rate applies to.

use std::convert::Infallible;
use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde_with::{DeserializeFromStr, SerializeDisplay};

use crate::names::TaskName;
use crate::tasks::input::TaskKey;

/// # Failure Rate Key
///
/// What a failure rate applies to: one task by its `package#task` id, or every
/// task with a name.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    JsonSchema,
    TypeGenerator,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[schemars(with = "String")]
pub enum RateKey {
    /// One task in one package.
    Id(TaskKey),
    /// Every task with this name, in any package.
    Task(TaskName),
}

impl FromStr for RateKey {
    type Err = Infallible;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        Ok(raw
            .parse::<TaskKey>()
            .map_or_else(|_| Self::Task(raw.into()), Self::Id))
    }
}

impl fmt::Display for RateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Id(id) => id.fmt(f),
            Self::Task(name) => name.fmt(f),
        }
    }
}
