//! The config's rules for tasks that must share a shard.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::duration::DurationSeconds;

/// Whether a task shares a shard with its planned in-package dependencies.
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
    /// `true`: they share.
    Join,
    /// `false`: they may split.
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

/// Which tasks must share a shard.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{SamePackage, DurationSeconds, UnitRules};
///
/// let units = UnitRules::default();
/// assert_eq!(units.same_package, SamePackage::Join);
/// assert_eq!(units.shared_prerequisite_seconds, DurationSeconds(30));
/// ```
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
    /// A task shares a shard with its planned in-package dependency.
    pub same_package: SamePackage,
    /// Tasks sharing a missed prerequisite heavier than this share a shard.
    pub shared_prerequisite_seconds: DurationSeconds,
}

impl Default for UnitRules {
    fn default() -> Self {
        Self {
            same_package: SamePackage::Join,
            shared_prerequisite_seconds: DurationSeconds(30),
        }
    }
}

#[cfg(test)]
mod tests;
