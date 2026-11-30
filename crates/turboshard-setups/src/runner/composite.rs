//! A composite action's steps and outputs.

use std::sync::{Arc, Mutex};

use futures::future::try_join_all;
use github_actions_models::action::Composite;

use super::{
    ActionInfo, ActionInputs, SetupRun, SetupStep, StepFrame, StepOutputs,
};
use crate::action::ActionDir;
use crate::check::SetupProblem;
use crate::expr::{ConditionStatus, build_object, show_text};
use crate::failure::RunError;
use crate::protocol::{EntryName, ProtocolError};
use crate::scope::StepMap;
use crate::stepspec::StepSpec;

/// A composite action being run by a `uses:` step.
pub(super) struct CompositeAction<'a> {
    /// The step that uses it.
    pub(super) step: &'a SetupStep<'a>,
    /// Where it is.
    pub(super) action: &'a ActionDir,
    /// How the runner names it.
    pub(super) info: &'a ActionInfo,
    /// Its steps.
    pub(super) composite: &'a Composite,
}

impl CompositeAction<'_> {
    /// The level its steps run at: its inputs, path and the env around it.
    fn build_frame(&self, inputs: &ActionInputs) -> StepFrame {
        StepFrame {
            steps: Arc::new(Mutex::new(StepMap::new())),
            inputs: Some(build_object(
                inputs.iter().map(|(k, v)| (k.0.as_str(), show_text(v))),
            )),
            action: Some(self.info.clone()),
            env: self
                .step
                .frame
                .env
                .iter()
                .cloned()
                .chain(self.step.env.iter().cloned())
                .collect(),
        }
    }

    /// Runs the steps, then reads the action's outputs.
    pub(super) async fn run_composite(
        &self,
        run: &mut SetupRun,
        inputs: &ActionInputs,
    ) -> Result<StepOutputs, RunError> {
        let local = self.build_frame(inputs);
        let specs = (self.composite.steps.iter())
            .map(StepSpec::from_action)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|reason| SetupProblem::Unsupported { reason })?;
        run.run_steps(&specs, &local, ConditionStatus::Success)
            .await?;
        let cx = run.build_expr_context(&local, ConditionStatus::Success);
        let cx = &cx;
        let wanted = (self.action.action.outputs.iter())
            .filter_map(|(name, out)| out.value.as_ref().map(|v| (name, v)));
        let pairs = try_join_all(wanted.map(|(name, value)| async move {
            let name =
                name.parse::<EntryName>().map_err(ProtocolError::from)?;
            Ok::<_, RunError>((name, cx.interpolate_text(value).await?))
        }))
        .await?;
        Ok(pairs.into_iter().collect())
    }
}
