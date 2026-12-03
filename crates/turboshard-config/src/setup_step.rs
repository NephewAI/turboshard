//! Workflow steps as a capability's `steps` holds them.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turboshard_plan::EnvVar;

use super::action_ref::ActionRef;

mod raw_step;
mod scalar_text;
mod step_error;
mod step_names;

use raw_step::RawStep;
pub use scalar_text::ScalarText;
pub use step_error::StepError;
pub use step_names::{StepId, StepInput};

/// What a step does.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum StepAction {
    /// Runs an action.
    Uses {
        /// The action.
        uses: ActionRef,
        /// Its inputs.
        #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
        with: BTreeMap<StepInput, ScalarText>,
    },
    /// Runs a script.
    Run {
        /// The script.
        #[generator(crate::generate_text())]
        run: String,
        /// The shell it runs in.
        #[generator(crate::generate_optional_text())]
        shell: Option<String>,
    },
}

/// A workflow step, as a job holds it.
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
#[serde(try_from = "RawStep", into = "RawStep")]
#[schemars(with = "RawStep")]
#[schemars(rename = "Step")]
pub struct SetupStep {
    /// The id later steps read outputs by.
    pub id: Option<StepId>,
    /// The name shown in the log.
    #[generator(crate::generate_optional_text())]
    pub name: Option<String>,
    /// The step's `if`.
    #[generator(crate::generate_optional_text())]
    pub condition: Option<String>,
    /// The action or the script.
    pub action: StepAction,
    /// Environment for the step.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    #[generator(crate::generate_optional_text())]
    pub working_directory: Option<String>,
    /// Whether a failure is ignored.
    pub continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    pub timeout_minutes: Option<ScalarText>,
}

#[cfg(test)]
mod tests;
