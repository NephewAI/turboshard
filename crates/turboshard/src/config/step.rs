//! Workflow steps as a capability's `steps` holds them.

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use serde::{Deserialize, Serialize};
use turboshard_plan::EnvVar;

use super::action_ref::ActionRef;
use super::text::{
    Script, ShellName, StepCondition, StepId, StepInput, StepName,
    WorkingDirectory,
};

mod error;
mod raw;
mod scalar;
mod schema;

pub use error::StepError;
use raw::RawStep;
pub use scalar::ScalarText;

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
        run: Script,
        /// The shell it runs in.
        shell: Option<ShellName>,
    },
}

/// A workflow step, as a job holds it.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(try_from = "RawStep", into = "RawStep")]
pub struct Step {
    /// The id later steps read outputs by.
    pub id: Option<StepId>,
    /// The name shown in the log.
    pub name: Option<StepName>,
    /// The step's `if`.
    pub condition: Option<StepCondition>,
    /// The action or the script.
    pub action: StepAction,
    /// Environment for the step.
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    pub working_directory: Option<WorkingDirectory>,
    /// Whether a failure is ignored.
    pub continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    pub timeout_minutes: Option<ScalarText>,
}
