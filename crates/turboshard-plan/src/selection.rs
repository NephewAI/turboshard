//! The config's `select` rules: which planned tasks stay.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Which planned tasks a run keeps.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum SelectRun {
    /// Tasks that missed the remote cache.
    Misses,
    /// Tasks in the file-based affected scope.
    Affected,
    /// Every planned task.
    All,
}

/// What to do with `cache: false` tasks, which never reach the cache.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum UncacheableRule {
    /// Keep them only when affected.
    Affected,
    /// Always keep them.
    Always,
    /// Never keep them.
    Never,
}

/// The planner's half of the config's `select` section.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{SelectRun, SelectSettings, UncacheableRule};
///
/// let selection = SelectSettings::default();
/// assert_eq!(selection.run, SelectRun::Misses);
/// assert_eq!(selection.uncacheable, UncacheableRule::Affected);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case", deny_unknown_fields, default)]
pub struct SelectSettings {
    /// Which tasks stay.
    pub run: SelectRun,
    /// What happens to `cache: false` tasks.
    pub uncacheable: UncacheableRule,
}

impl Default for SelectSettings {
    fn default() -> Self {
        Self {
            run: SelectRun::Misses,
            uncacheable: UncacheableRule::Affected,
        }
    }
}

#[cfg(test)]
mod tests;
