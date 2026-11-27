//! Explanations: a reason at each step for the tasks `explain` names.

mod explainer;

use serde::Serialize;

use crate::names::ReasonText;
use crate::task::TaskKey;

pub(crate) use explainer::Explainer;

/// A step of the planning algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Step {
    /// Whether the task is planned and kept.
    Select,
    /// What it needs, and from where.
    Needs,
    /// What it is planned at.
    Weigh,
    /// Which tasks it shares a shard with.
    Unit,
    /// Which pools may take it.
    Eligible,
    /// How many runners its class took.
    Runners,
    /// Where it was placed.
    Placed,
    /// That `defer-to` left it out.
    Deferred,
}

/// One reason, at one step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Reason {
    /// The step.
    pub step: Step,
    /// What happened there.
    pub text: ReasonText,
}

/// Why one task went where it did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Explanation {
    /// The task.
    pub task: TaskKey,
    /// A reason for each step it reached.
    pub reasons: Vec<Reason>,
}

impl Reason {
    /// A reason at a step.
    pub(super) fn new(step: Step, text: String) -> Self {
        Self {
            step,
            text: ReasonText(text),
        }
    }
}
