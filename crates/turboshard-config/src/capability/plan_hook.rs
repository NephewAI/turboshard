//! The plan hook, a list of workflow steps that `plan` runs while it hashes.

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::capability::step::SetupStep;
use crate::model::non_empty::NonEmpty;

/// # Plan Hook
///
/// Workflow steps that `plan` runs at its start, at the same time as the
/// hashing and the GitHub reads, so a repository can add its own merge-queue,
/// run-ahead or stack logic. The steps are the ones a setup has.
///
/// # Examples
///
/// ```
/// use turboshard_config::PlanHook;
///
/// let hook: PlanHook =
///     serde_saphyr::from_str("steps: [{ run: ./queue.sh }]").unwrap();
/// assert_eq!(hook.steps.len(), 1);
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
    /// The steps of the hook, run in order; at least one. What they write to
    /// `GITHUB_OUTPUT` is the hook's outputs, a later write winning.
    pub steps: NonEmpty<Vec<SetupStep>>,
    /// The steps that run when the plan ends, whether it passed or not; empty
    /// means none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    pub post: Vec<SetupStep>,
}
