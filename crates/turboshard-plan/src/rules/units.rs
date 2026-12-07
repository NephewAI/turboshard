//! The config's `units` section: the rules for tasks that must share a shard.

use std::time::Duration;

use bolero_generator::{TypeGenerator, ValueGenerator};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::{DurationSeconds, serde_as};

/// # Same-Package Rule
///
/// Whether a task shares a shard with the planned dependencies in its own
/// package. It reads and writes as a boolean in the config.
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
#[serde(from = "bool", into = "bool")]
#[schemars(with = "bool")]
pub enum SamePackage {
    /// The config value `true`: the task shares a shard with those
    /// dependencies.
    Join,
    /// The config value `false`: the task may land on a different shard.
    Separate,
}

impl From<bool> for SamePackage {
    fn from(joined: bool) -> Self {
        if joined { Self::Join } else { Self::Separate }
    }
}

impl From<SamePackage> for bool {
    fn from(rule: SamePackage) -> Self {
        rule == SamePackage::Join
    }
}

/// # Unit Rules
///
/// The config's rules for which tasks must share a shard. Together the tasks
/// that share a shard form one unit, which the planner never splits.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
/// use turboshard_plan::{SamePackage, UnitRules};
///
/// let units = UnitRules::default();
/// assert_eq!(units.same_package, SamePackage::Join);
/// assert_eq!(units.shared_prerequisite_seconds, Duration::from_secs(30));
/// ```
#[serde_as]
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct UnitRules {
    /// Whether a task shares a shard with its planned dependency in the same
    /// package.
    pub same_package: SamePackage,
    /// Tasks that share a missed prerequisite heavier than this many seconds
    /// share a shard. Zero turns the rule off.
    #[serde_as(as = "DurationSeconds")]
    #[generator((0..3_600u64).map_gen(Duration::from_secs))]
    pub shared_prerequisite_seconds: Duration,
}

impl Default for UnitRules {
    fn default() -> Self {
        Self {
            same_package: SamePackage::Join,
            shared_prerequisite_seconds: Duration::from_secs(30),
        }
    }
}

#[cfg(test)]
mod tests;
