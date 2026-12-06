//! Workflow steps as a capability's `steps` holds them.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use raw_step::RawStep;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::EnvVar;

use super::action_ref::ActionRef;

mod raw_step;
mod scalar_text;
mod step_error;
mod step_names;

pub use scalar_text::ScalarText;
pub use step_error::StepError;
pub use step_names::{StepId, StepInput};

/// What a step does: `uses` an action or `run`s a script.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(untagged)]
pub enum StepAction {
    /// Runs an action.
    Uses {
        /// An action: `$/path`, or `owner/repo[/path]@<sha>`.
        uses: ActionRef,
        /// The action's inputs.
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
        with: BTreeMap<StepInput, ScalarText>,
    },
    /// Runs a script.
    Run {
        /// A script.
        #[generator(crate::generate_text())]
        run: String,
        /// The shell for the script.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[generator(crate::generate_optional_text())]
        shell: Option<String>,
    },
}

/// A workflow step, as a job holds it: `uses` an action or `run`s a script.
///
/// # Examples
///
/// ```
/// use turboshard_config::{SetupStep, StepAction};
///
/// let step: SetupStep = serde_yaml_ng::from_str("run: make").unwrap();
/// assert!(matches!(step.action, StepAction::Run { .. }));
/// let both = "run: make\nuses: $/a";
/// assert!(serde_yaml_ng::from_str::<SetupStep>(both).is_err());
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
#[serde(rename_all = "kebab-case", try_from = "RawStep")]
#[schemars(rename = "Step", !try_from)]
pub struct SetupStep {
    /// The id later steps read outputs by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<StepId>,
    /// The name shown in the log.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub name: Option<String>,
    /// The step's `if`.
    #[serde(rename = "if", skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub condition: Option<String>,
    /// The action or the script.
    #[serde(flatten)]
    pub action: StepAction,
    /// Environment for the step.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub working_directory: Option<String>,
    /// Whether a failure is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<ScalarText>,
}

#[cfg(test)]
mod tests;
