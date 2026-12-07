//! The explanation types that give a reason at each planning step for the tasks
//! `explain` names.

mod explainer;

use serde::Serialize;

use crate::names::ReasonText;
use crate::tasks::input::TaskKey;

pub(crate) use explainer::TaskExplainer;

/// # Planning Step
///
/// One step of the planning algorithm, at which an explanation can give a
/// reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PlanStep {
    /// Whether the task is planned and kept.
    Select,
    /// What the task needs, and where those needs come from.
    Needs,
    /// The weight that the plan gives the task.
    Weigh,
    /// Which tasks the task shares a shard with.
    Unit,
    /// Which pools may take the task.
    Eligible,
    /// How many runners the task's class took.
    Runners,
    /// Where the plan placed the task.
    Placed,
    /// That `defer-to` left the task out.
    Deferred,
}

/// # Step Reason
///
/// One reason that the planner gives at one planning step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StepReason {
    /// The planning step that the reason belongs to.
    pub step: PlanStep,
    /// What happened at that step.
    pub text: ReasonText,
}

/// # Task Explanation
///
/// The reasons why one task went where it did, which the binary prints for each
/// task in the `explain` input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskExplanation {
    /// The task that the explanation is about.
    pub task: TaskKey,
    /// A reason for each step that the task reached.
    pub reasons: Vec<StepReason>,
}

impl StepReason {
    /// Creates a reason for a step.
    pub(super) fn new(step: PlanStep, text: String) -> Self {
        Self {
            step,
            text: ReasonText(text),
        }
    }
}
