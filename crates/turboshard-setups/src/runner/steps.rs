//! This module runs a setup's steps in order.

use futures::future::BoxFuture;

use super::ready::ReadyStep;
use super::script::ScriptStep;
use super::settled::SettledStep;
use super::uses::UsesStep;
use super::{SetupRun, SetupStep, StepFrame, StepOutputs};
use crate::SetupError;
use crate::expr::{ConditionStatus, ExprContext};
use crate::runner::spec::{StepMode, StepSpec, StepWork};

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
        match ReadyStep::judge_step(spec, frame, cx, label).await? {
            Some(ready) => {
                self.log.push_note(&format!("step: {}", ready.label));
                self.run_ready_step(ready).await
            }
            None => SettledStep::build_skipped().conclude_step(
                frame,
                spec,
                &mut self.log,
            ),
        }
    }

    /// Runs a step that will run, or starts it in the background.
    async fn run_ready_step(
        &mut self,
        ready: ReadyStep<'_>,
    ) -> Result<(), SetupError> {
        match ready.spec.mode {
            StepMode::Background => {
                self.start_background(&ready);
                Ok(())
            }
            StepMode::Foreground => {
                let (spec, frame) = (ready.spec, ready.frame);
                let result = self
                    .perform_step_work(spec, frame, &ready.cx, &ready.label)
                    .await;
                self.keep_top_level_outputs(frame, &result);
                SettledStep::from_result(result, ready.tolerate).conclude_step(
                    frame,
                    spec,
                    &mut self.log,
                )
            }
        }
    }

    /// Does the work that a step names: running a script, using an action or
    /// controlling the background steps.
    pub(super) async fn perform_step_work(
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
                ScriptStep {
                    step: &step,
                    source: script,
                    shell: shell.as_ref(),
                    directory: directory.as_ref(),
                }
                .run_script(self)
                .await
            }
            StepWork::Uses { uses, with } => {
                UsesStep {
                    step: &step,
                    id: spec.exposed_id(),
                    target: uses,
                    with,
                }
                .run_uses(self)
                .await
            }
            StepWork::Control(control) => self.run_control(control).await,
        }
    }
}
