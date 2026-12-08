//! The workflow step type that a capability's `steps` and `post` lists hold.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use raw::RawStep;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, StepId, StepInput};

use crate::capability::action::ActionRef;

mod raw;
mod scalar;

pub use scalar::ScalarText;

/// # Step Action
///
/// What a step does: it either `uses` an action or `run`s a script.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(untagged)]
pub enum StepAction {
    /// Runs an action.
    Uses {
        /// The action to run, as `$/path` or `owner/repo[/path]@<sha>`.
        uses: ActionRef,
        /// The inputs passed to the action, keyed by input name.
        #[serde(skip_serializing_if = "BTreeMap::is_empty")]
        #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
        with: BTreeMap<StepInput, ScalarText>,
    },
    /// Runs a script.
    Run {
        /// The script text.
        #[generator(crate::generated_text::generate_text())]
        run: String,
        /// The shell that runs the script; `None` means the runner's default
        /// shell.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[generator(crate::generated_text::generate_optional_text())]
        shell: Option<String>,
    },
}

/// # Setup Step
///
/// One workflow step of a capability, written like a step in a GitHub job: it
/// either `uses` an action or `run`s a script.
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
    /// The id that later steps use to read this step's outputs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<StepId>,
    /// The name that the log shows for the step.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub name: Option<String>,
    /// The step's `if` expression; `None` means the step always runs.
    #[serde(rename = "if", skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub condition: Option<String>,
    /// The action or the script that the step runs.
    #[serde(flatten)]
    pub action: StepAction,
    /// The environment variables set for the step; empty means none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory that the step runs in; `None` means the workspace root.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub working_directory: Option<String>,
    /// Whether the job ignores a failure of this step; `None` means a failure
    /// stops the job.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_on_error: Option<ScalarText>,
    /// The number of minutes before GitHub cancels the step; `None` means the
    /// GitHub default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<ScalarText>,
}

#[cfg(test)]
mod step_tests;
