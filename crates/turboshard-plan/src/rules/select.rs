//! The config's `select` section: which planned tasks a run keeps.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::tasks::input::AffectedScope;
use crate::tasks::selected::TaskVerdict;

/// # Task Selection Mode
///
/// Decides which planned tasks a run keeps. It is the `run` key of the config's
/// `select` section.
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
    /// Keeps the tasks that missed the remote cache.
    Misses,
    /// Keeps the tasks in the file-based affected scope, which `turbo` computes
    /// from changed files.
    Affected,
    /// Keeps every planned task.
    All,
}

/// # Uncacheable Task Rule
///
/// Decides what happens to tasks with `cache: false`, which never reach the
/// remote cache. It is the `uncacheable` key of the config's `select` section.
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
    /// Keeps an uncacheable task only when it is in the affected scope.
    Affected,
    /// Always keeps an uncacheable task.
    Always,
    /// Never keeps an uncacheable task.
    Never,
}

impl UncacheableRule {
    /// Returns the verdict on an uncacheable task in this scope.
    pub(crate) fn judge_uncached(self, scope: AffectedScope) -> TaskVerdict {
        match (self, scope) {
            (Self::Never, _) => TaskVerdict::NeverUncached,
            (Self::Always, _) | (Self::Affected, AffectedScope::Affected) => {
                TaskVerdict::Uncached
            }
            (Self::Affected, AffectedScope::Unaffected) => {
                TaskVerdict::Unaffected
            }
        }
    }
}

/// # Selection Settings
///
/// The planner's half of the config's `select` section. It defaults to keeping
/// cache misses, and to keeping uncacheable tasks only when they are affected.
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
    /// Which planned tasks the run keeps.
    pub run: SelectRun,
    /// What happens to tasks with `cache: false`.
    pub uncacheable: UncacheableRule,
}

impl SelectSettings {
    /// # Run Override
    ///
    /// Returns the settings with `run` replaced when one is given, such as the
    /// action's `scope` input over the config's `select.run`.
    ///
    /// ```
    /// use turboshard_plan::{SelectRun, SelectSettings};
    ///
    /// let kept = SelectSettings::default().with_run(None);
    /// assert_eq!(kept.run, SelectRun::Misses);
    /// ```
    #[must_use]
    pub fn with_run(self, run: Option<SelectRun>) -> Self {
        Self {
            run: run.unwrap_or(self.run),
            ..self
        }
    }
}

impl Default for SelectSettings {
    fn default() -> Self {
        Self {
            run: SelectRun::Misses,
            uncacheable: UncacheableRule::Affected,
        }
    }
}
