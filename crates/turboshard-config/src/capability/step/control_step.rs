//! The steps that wait for background steps or cancel one.

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::Serialize;
use turboshard_plan::StepId;

use super::{ScalarText, WaitAllMarker, WaitedIds};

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
