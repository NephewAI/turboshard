//! The `shards` input: the formula, a fixed count, or one runner per unit.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Deserializer, de};

use crate::max_runners::MaxRunners;
use crate::names::InputText;
use crate::runner_count::RunnerCount;

/// How many runners each job group gets.
///
/// # Examples
///
/// ```
/// use turboshard_plan::ShardCount;
///
/// assert_eq!("auto".parse::<ShardCount>(), Ok(ShardCount::Auto));
/// assert_eq!("per-task".parse::<ShardCount>(), Ok(ShardCount::PerTask));
/// assert!("0".parse::<ShardCount>().is_err());
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, TypeGenerator)]
pub enum ShardCount {
    /// The planner's formula.
    #[default]
    Auto,
    /// This many runners, from 1 to 256.
    Fixed(MaxRunners),
    /// One runner per unit: one task, unless tasks must share a shard.
    PerTask,
}

/// A shard count that is not auto, per-task or a count from 1 to 256.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "shards must be auto, per-task or a whole number from 1 to 256, got {raw}"
)]
pub struct ShardCountError {
    /// What was written.
    pub raw: InputText,
}

impl ShardCount {
    /// Runners a group wants, or none when auto has no formula.
    pub(crate) fn want_runners(
        self,
        formula: Option<RunnerCount>,
        classes: usize,
        units: usize,
    ) -> Option<usize> {
        let wanted = match self {
            Self::Auto => formula.map(|n| usize::from(n.0)),
            Self::Fixed(count) => Some(usize::from(count.as_count())),
            Self::PerTask => Some(units),
        };
        wanted.map(|n| n.max(classes))
    }
}

impl FromStr for ShardCount {
    type Err = ShardCountError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw {
            "auto" => Ok(Self::Auto),
            "per-task" => Ok(Self::PerTask),
            count => {
                count.parse::<MaxRunners>().map(Self::Fixed).map_err(|_| {
                    ShardCountError {
                        raw: InputText::from(raw),
                    }
                })
            }
        }
    }
}

impl fmt::Display for ShardCount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auto => f.write_str("auto"),
            Self::Fixed(count) => write!(f, "{count}"),
            Self::PerTask => f.write_str("per-task"),
        }
    }
}

impl<'de> Deserialize<'de> for ShardCount {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        String::deserialize(de)?.parse().map_err(de::Error::custom)
    }
}

#[cfg(test)]
mod tests;
