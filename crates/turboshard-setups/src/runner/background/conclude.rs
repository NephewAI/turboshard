//! This module runs the steps that wait for background steps or cancel them,
//! and takes over what those steps left.

use turboshard_config::StepId;

use super::{FinishedStep, StartedStep};
use crate::SetupError;
use crate::runner::spec::{ControlWork, GENERATED_ID_PREFIX};
use crate::runner::{SetupRun, SharedSetupState, StepOutputs};

impl SetupRun {
    /// Does what a control step says to the background steps.
    pub(in crate::runner) async fn run_control(
        &mut self,
        control: &ControlWork,
    ) -> Result<StepOutputs, SetupError> {
        match control {
            ControlWork::Wait { ids } => self.run_wait(ids).await,
            ControlWork::WaitAll => self.run_wait_all().await,
            ControlWork::Cancel { id } => self.run_cancel(id).await,
        }
    }

    /// Waits for a started step and takes over what it left: its env, its path,
    /// its log and its result under `steps.<id>`.
    async fn conclude_started(
        &mut self,
        step: StartedStep,
    ) -> Result<(), SetupError> {
        let finished = step
            .task
            .await
            .unwrap_or_else(|_| FinishedStep::from_stop(&step.label));
        SharedSetupState::lock_cell(&self.scope)
            .own
            .overlay_later(&finished.exports);
        self.log
            .push_note(&format!("background step: {}", step.label));
        self.log.push_log(&finished.log);
        finished
            .settled
            .conclude_step(&step.frame, &step.spec, &mut self.log)
    }

    /// Concludes the steps in order and returns the first failure.
    async fn conclude_all(
        &mut self,
        steps: Vec<StartedStep>,
    ) -> Result<(), SetupError> {
        let mut first = None;
        for step in steps {
            if let Err(error) = self.conclude_started(step).await {
                first.get_or_insert(error);
            }
        }
        first.map_or(Ok(()), Err)
    }

    /// Waits for the background steps with these ids.
    async fn run_wait(
        &mut self,
        ids: &[StepId],
    ) -> Result<StepOutputs, SetupError> {
        let waited = self.background.take_where(|step| {
            step.spec.id.as_ref().is_some_and(|id| ids.contains(id))
        });
        ids.iter()
            .filter(|id| waited.iter().all(|s| s.spec.id.as_ref() != Some(*id)))
            .filter(|id| !id.0.starts_with(GENERATED_ID_PREFIX))
            .for_each(|id| {
                self.log.push_note(&format!(
                    "no background step `{id}` is waiting"
                ));
            });
        self.conclude_all(waited).await.map(|()| StepOutputs::new())
    }

    /// Waits for every background step that no step has waited for yet.
    async fn run_wait_all(&mut self) -> Result<StepOutputs, SetupError> {
        let all = self.background.take_where(|_| true);
        self.conclude_all(all).await.map(|()| StepOutputs::new())
    }

    /// Stops the background step with this id. A failure that the step had
    /// before the stop counts when the setup finishes.
    async fn run_cancel(
        &mut self,
        id: &StepId,
    ) -> Result<StepOutputs, SetupError> {
        let stopped = self
            .background
            .take_where(|step| step.spec.id.as_ref() == Some(id));
        for step in &stopped {
            step.cancel.cancel();
        }
        if let Err(error) = self.conclude_all(stopped).await {
            SharedSetupState::lock_cell(&self.background.unreported)
                .push(error);
        }
        Ok(StepOutputs::new())
    }

    /// Waits for the background steps that no `cancel` step names, then reports
    /// the failure that a cancelled step had.
    pub(crate) async fn finish_background(&mut self) -> Result<(), SetupError> {
        let kept = &self.background.kept;
        let rest = self.background.take_where(|step| {
            step.spec.id.as_ref().is_none_or(|id| !kept.contains(id))
        });
        let waited = self.conclude_all(rest).await;
        waited.and(self.background.take_unreported())
    }
}
