//! Workflow steps as a capability's `steps` holds them.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::{EnvVar, NoStrays};

use super::action_ref::ActionRef;

mod scalar_text;
mod step_names;

pub use scalar_text::ScalarText;
pub use step_names::{StepId, StepInput};

/// What a step does: `uses` an action or `run`s a script.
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
#[serde(rename_all = "kebab-case")]
pub enum StepAction {
    /// An action: `$/path`, or `owner/repo[/path]@<sha>`.
    Uses(ActionRef),
    /// A script.
    Run(#[generator(crate::generate_text())] String),
}

/// A workflow step, as a job holds it: `uses` an action or `run`s a script.
///
/// # Examples
///
/// ```
/// use turboshard_config::{SetupStep, StepAction};
///
/// let step: SetupStep = serde_yaml_ng::from_str("run: make").unwrap();
/// assert!(matches!(step.action, StepAction::Run(_)));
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
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "Step")]
pub struct SetupStep {
    /// The id later steps read outputs by.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<StepId>,
    /// The name shown in the log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub name: Option<String>,
    /// The step's `if`.
    #[serde(default, rename = "if", skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub condition: Option<String>,
    /// The action or the script.
    #[serde(flatten)]
    pub action: StepAction,
    /// The action's inputs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub with: BTreeMap<StepInput, ScalarText>,
    /// The shell for the script.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub shell: Option<String>,
    /// Environment for the step.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[generator(crate::generate_optional_text())]
    pub working_directory: Option<String>,
    /// Whether a failure is ignored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_minutes: Option<ScalarText>,
    /// Refuses any other key.
    #[serde(flatten, skip_serializing)]
    #[schemars(skip)]
    strays: NoStrays,
}

#[cfg(test)]
mod tests;
