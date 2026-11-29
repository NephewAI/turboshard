//! Running a setup's steps in order.

use futures::future::BoxFuture;

use super::script::Script;
use super::settled::Settled;
use super::uses::Uses;
use super::{Frame, Outputs, Run, Step};
use crate::actions::setups::expr::{ExprContext, ExprText, Status};
use crate::actions::setups::failure::RunError;
use crate::actions::setups::spec::StepId;
use crate::actions::setups::stepspec::{StepSpec, StepWork};

impl Run {
    /// Runs `specs` in order; a step after a failure runs if its `if` says so.
    pub(crate) fn steps<'a>(
        &'a mut self,
        specs: &'a [StepSpec],
        frame: &'a Frame,
    ) -> BoxFuture<'a, Result<(), RunError>> {
        Box::pin(async move {
            let mut status = Status::Success;
            let mut first = None;
            for (index, spec) in specs.iter().enumerate() {
                if let Err(error) = self.step(spec, frame, status, index).await
                {
                    status = Status::Failure;
                    first.get_or_insert(error);
                }
            }
            first.map_or(Ok(()), Err)
        })
    }

    /// Runs one step, recording its result.
    async fn step(
        &mut self,
        spec: &StepSpec,
        frame: &Frame,
        status: Status,
        index: usize,
    ) -> Result<(), RunError> {
        let label = spec.label(index);
        let cx = self.expr(frame, status);
        let default = ExprText::from("success()");
        let wanted = cx
            .condition(spec.condition.as_ref().unwrap_or(&default).as_ref())
            .await?;
        if !wanted {
            return Settled::skipped().conclude(frame, spec, &mut self.log);
        }
        let tolerate = match &spec.tolerate {
            Some(text) => cx.condition(text.as_ref()).await?,
            None => false,
        };
        self.log.note(&format!("step: {label}"));
        let result = self.work(spec, frame, &cx, &label).await;
        Settled::of(result, tolerate).conclude(frame, spec, &mut self.log)
    }

    /// Does what a step says.
    async fn work(
        &mut self,
        spec: &StepSpec,
        frame: &Frame,
        cx: &ExprContext,
        label: &StepId,
    ) -> Result<Outputs, RunError> {
        let step = Step::of(spec, label, frame, cx).await?;
        match &spec.work {
            StepWork::Run {
                script,
                shell,
                directory,
            } => {
                let shell = shell.as_ref();
                let directory = directory.as_ref();
                let script = Script {
                    step: &step,
                    source: script,
                    shell,
                    directory,
                };
                script.run(self).await
            }
            StepWork::Uses { uses, with } => {
                Uses {
                    step: &step,
                    id: spec.id.as_ref(),
                    text: uses,
                    with,
                }
                .run(self)
                .await
            }
        }
    }
}
