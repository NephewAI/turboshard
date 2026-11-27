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
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum Uncacheable {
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
/// use turboshard_plan::{SelectRun, Selection, Uncacheable};
///
/// let selection = Selection::default();
/// assert_eq!(selection.run, SelectRun::Misses);
/// assert_eq!(selection.uncacheable, Uncacheable::Affected);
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
pub struct Selection {
    /// Which tasks stay.
    pub run: SelectRun,
    /// What happens to `cache: false` tasks.
    pub uncacheable: Uncacheable,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            run: SelectRun::Misses,
            uncacheable: Uncacheable::Affected,
        }
    }
}

#[cfg(test)]
mod tests;
