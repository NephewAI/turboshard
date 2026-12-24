//! The plan hook, a list of workflow steps that `plan` runs, and when it does.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capability::step::SetupStep;
use crate::model::non_empty::NonEmpty;

/// # Hook Moment
///
/// When `plan` starts a hook.
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum HookMoment {
    /// At the plan's start, at the same time as the hashing and the GitHub
    /// reads.
    #[default]
    PlanStarts,
    /// Once the recorded traces are judged, and only when some tasks would be
    /// skipped if files they read had not changed. The hook then says which of
    /// those tasks the changes cannot affect.
    TracesChanged,
}

/// # Plan Hook
///
/// Workflow steps that `plan` runs beside its own work, so a repository can
/// add its own merge-queue, run-ahead or stack logic, or tell which tasks a
/// change cannot affect. The steps are the ones a setup has.
///
/// # Examples
///
/// ```
/// use turboshard_config::{HookMoment, PlanHook};
///
/// let hook: PlanHook =
///     serde_saphyr::from_str("steps: [{ run: ./queue.sh }]").unwrap();
/// assert_eq!(hook.steps.len(), 1);
/// assert_eq!(hook.when, HookMoment::PlanStarts);
/// assert!(serde_saphyr::from_str::<PlanHook>("steps: []").is_err());
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct PlanHook {
    /// When the plan starts the hook; defaults to `plan-starts`.
    #[serde(default)]
    pub when: HookMoment,
    /// The steps of the hook, run in order; at least one. What they write to
    /// `GITHUB_OUTPUT` is the hook's outputs, a later write winning.
    pub steps: NonEmpty<Vec<SetupStep>>,
    /// The steps that run when the plan ends, whether it passed or not; empty
    /// means none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub post: Vec<SetupStep>,
}
