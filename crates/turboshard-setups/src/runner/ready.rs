//! This module holds a step whose `if` holds, before it runs or starts in the
//! background.

use super::StepFrame;
use super::spec::StepSpec;
use crate::SetupError;
use crate::expr::ExprContext;

/// A step that will run, with the contexts as they were when it came up.
pub(super) struct ReadyStep<'a> {
    /// The step as the config wrote it.
    pub(super) spec: &'a StepSpec,
    /// The level of steps that the step belongs to.
    pub(super) frame: &'a StepFrame,
    /// What the step's expressions read.
    pub(super) cx: ExprContext,
    /// The label that names the step in logs and errors.
    pub(super) label: String,
    /// Whether `continue-on-error` lets the step's failure pass.
    pub(super) tolerate: bool,
}

impl<'a> ReadyStep<'a> {
    /// Judges the step's `if` and its `continue-on-error` in `cx`, and returns
    /// the step, or `None` when its `if` does not hold.
    pub(super) async fn judge_step(
        spec: &'a StepSpec,
        frame: &'a StepFrame,
        cx: ExprContext,
        label: String,
    ) -> Result<Option<Self>, SetupError> {
        let default = String::from("success()");
        let condition = spec.condition.as_ref().unwrap_or(&default);
        if !cx.evaluate_condition(condition.as_ref()).await? {
            return Ok(None);
        }
        let tolerate = match &spec.tolerate {
            Some(text) => cx.evaluate_condition(text.as_ref()).await?,
            None => false,
        };
        Ok(Some(Self {
            spec,
            frame,
            cx,
            label,
            tolerate,
        }))
    }
}
