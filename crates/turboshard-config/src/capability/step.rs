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
mod wait_all_marker;
mod waited_ids;

pub use scalar::ScalarText;
pub use wait_all_marker::WaitAllMarker;
pub use waited_ids::WaitedIds;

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

/// # Work Step
///
/// A workflow step that does work: it either `uses` an action or `run`s a
/// script, in the foreground or in the background.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[schemars(inline)]
#[serde(rename_all = "kebab-case")]
pub struct WorkStep {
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
    /// Whether the step runs in the background, so the next step starts
    /// without waiting for it; `None` means it runs in the foreground.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<ScalarText>,
}

/// # Control Action
///
/// What a control step does to the background steps: it waits for some of
/// them, waits for all of them or cancels one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[serde(untagged)]
pub enum ControlAction {
    /// Waits until the named background steps have finished.
    Wait {
        /// The ids of the background steps, written as one id or a list.
        wait: WaitedIds,
    },
    /// Waits until every background step has finished.
    WaitAll {
        /// The marker `wait-all:`, which takes no value or a boolean.
        #[serde(rename = "wait-all")]
        wait_all: WaitAllMarker,
    },
    /// Stops a background step.
    Cancel {
        /// The id of the background step to stop.
        cancel: StepId,
    },
}

/// # Control Step
///
/// A step that waits for background steps or cancels one. It always runs, takes
/// no `if` and does no work of its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[schemars(inline)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct ControlStep {
    /// The id that later steps use to read this step's result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<StepId>,
    /// The name that the log shows for the step.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[generator(crate::generated_text::generate_optional_text())]
    pub name: Option<String>,
    /// What the step does to the background steps.
    #[serde(flatten)]
    pub action: ControlAction,
    /// The `continue-on-error` that GitHub's schema allows here; the runner
    /// does not apply it to a control step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub continue_on_error: Option<ScalarText>,
}

/// # Parallel Step
///
/// A group of `run` and `uses` steps that run together as background steps,
/// followed by a wait for exactly those steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema, TypeGenerator)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
pub struct ParallelStep {
    /// The steps of the group, which cannot hold control or parallel steps.
    #[generator(produce::<Vec<_>>().with().len(1usize..=2))]
    pub parallel: Vec<WorkStep>,
}

/// # Setup Step
///
/// One workflow step of a capability, written like a step in a GitHub job: it
/// either does work, with `uses` or `run`, or controls the background steps
/// with `wait`, `wait-all` or `cancel`.
///
/// # Examples
///
/// ```
/// use turboshard_config::{SetupStep, StepAction};
///
/// let step: SetupStep = serde_saphyr::from_str("run: make").unwrap();
/// assert!(matches!(
///     step,
///     SetupStep::Work(work) if matches!(work.action, StepAction::Run { .. })
/// ));
/// let both = "run: make\nuses: $/a";
/// assert!(serde_saphyr::from_str::<SetupStep>(both).is_err());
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
#[serde(untagged, try_from = "RawStep")]
#[schemars(rename = "Step", !try_from)]
pub enum SetupStep {
    /// A step that uses an action or runs a script.
    Work(Box<WorkStep>),
    /// A step that waits for background steps or cancels one.
    Control(ControlStep),
    /// A group of steps that run together.
    Parallel(ParallelStep),
}

impl SetupStep {
    /// # Step Id
    ///
    /// Returns the id of the step, or `None` when it has none.
    #[must_use]
    pub const fn step_id(&self) -> Option<&StepId> {
        match self {
            Self::Work(work) => work.id.as_ref(),
            Self::Control(control) => control.id.as_ref(),
            Self::Parallel(_) => None,
        }
    }
}

#[cfg(test)]
mod step_tests;
