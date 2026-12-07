//! This module runs a setup's steps in order.

use futures::future::BoxFuture;

use super::script::ScriptStep;
use super::settled::SettledStep;
use super::uses::UsesStep;
use super::{SetupRun, SetupStep, StepFrame, StepOutputs};
use crate::SetupError;
use crate::expr::{ConditionStatus, ExprContext};
use crate::runner::spec::{StepSpec, StepWork};

impl SetupRun {
    /// Runs `specs` in order from the `start` status. A later step runs only if
    /// its `if` says so.
    pub(crate) fn run_steps<'a>(
        &'a mut self,
        specs: &'a [StepSpec],
        frame: &'a StepFrame,
        start: ConditionStatus,
    ) -> BoxFuture<'a, Result<(), SetupError>> {
        Box::pin(async move {
            let mut status = start;
            let mut first = None;
            for (index, spec) in specs.iter().enumerate() {
                if let Err(error) =
                    self.run_step(spec, frame, status, index).await
                {
                    status = ConditionStatus::Failure;
                    first.get_or_insert(error);
                }
            }
            first.map_or(Ok(()), Err)
        })
    }

    /// Runs one step and records its result.
    async fn run_step(
        &mut self,
        spec: &StepSpec,
        frame: &StepFrame,
        status: ConditionStatus,
        index: usize,
    ) -> Result<(), SetupError> {
        let label = spec.step_label(index);
        let cx = self.build_expr_context(frame, status);
        let default = String::from("success()");
        let wanted = cx
            .evaluate_condition(
                spec.condition.as_ref().unwrap_or(&default).as_ref(),
            )
            .await?;
        if wanted {
            let tolerate = match &spec.tolerate {
                Some(text) => cx.evaluate_condition(text.as_ref()).await?,
                None => false,
            };
            self.log.push_note(&format!("step: {label}"));
            let result = self.perform_step_work(spec, frame, &cx, &label).await;
            SettledStep::from_result(result, tolerate).conclude_step(
                frame,
                spec,
                &mut self.log,
            )
        } else {
            SettledStep::build_skipped().conclude_step(
                frame,
                spec,
                &mut self.log,
            )
        }
    }

    /// Does the work that a step names, either running a script or using an
    /// action.
    async fn perform_step_work(
        &mut self,
        spec: &StepSpec,
        frame: &StepFrame,
        cx: &ExprContext,
        label: &String,
    ) -> Result<StepOutputs, SetupError> {
        let step = SetupStep::evaluate_env(spec, label, frame, cx).await?;
        match &spec.work {
            StepWork::Run {
                script,
                shell,
                directory,
            } => {
                let shell = shell.as_ref();
                let directory = directory.as_ref();
                let script = ScriptStep {
                    step: &step,
                    source: script,
                    shell,
                    directory,
                };
                script.run_script(self).await
            }
            StepWork::Uses { uses, with } => {
                UsesStep {
                    step: &step,
                    id: spec.id.as_ref(),
                    target: uses,
                    with,
                }
                .run_uses(self)
                .await
            }
        }
    }
}
