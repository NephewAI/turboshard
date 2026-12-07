//! This module runs the steps of a composite action and reads its outputs.

use std::sync::{Arc, Mutex};

use futures::future::try_join_all;
use github_actions_models::action::Composite;

use super::{
    ActionInfo, ActionInputs, SetupRun, SetupStep, StepFrame, StepOutputs,
};
use crate::SetupError;
use crate::expr::ConditionStatus;
use crate::protocol::EntryName;
use crate::runner::dir::ActionDir;
use crate::runner::record::StepMap;
use crate::runner::spec::StepSpec;
use serde_json::json;

/// A composite action that a `uses:` step runs.
pub(super) struct CompositeAction<'a> {
    /// The step that uses the action.
    pub(super) step: &'a SetupStep<'a>,
    /// The directory and metadata of the action.
    pub(super) action: &'a ActionDir,
    /// How the runner names the action.
    pub(super) info: &'a ActionInfo,
    /// The steps of the action.
    pub(super) composite: &'a Composite,
}

impl CompositeAction<'_> {
    /// Builds the level that the steps run at, from the action's inputs, its
    /// path and the env around it.
    fn build_frame(&self, inputs: &ActionInputs) -> StepFrame {
        StepFrame {
            steps: Arc::new(Mutex::new(StepMap::new())),
            inputs: Some(json!(inputs)),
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

    /// Runs the steps of the action, then reads the action's outputs.
    pub(super) async fn run_composite(
        &self,
        run: &mut SetupRun,
        inputs: &ActionInputs,
    ) -> Result<StepOutputs, SetupError> {
        let local = self.build_frame(inputs);
        let specs = (self.composite.steps.iter())
            .map(StepSpec::from_action)
            .collect::<Result<Vec<_>, _>>()
            .map_err(SetupError::from)?;
        run.run_steps(&specs, &local, ConditionStatus::Success)
            .await?;
        let cx = run.build_expr_context(&local, ConditionStatus::Success);
        let cx = &cx;
        let wanted = (self.action.action.outputs.iter())
            .filter_map(|(name, out)| out.value.as_ref().map(|v| (name, v)));
        let pairs = try_join_all(wanted.map(|(name, value)| async move {
            let name = name.parse::<EntryName>().map_err(SetupError::from)?;
            Ok::<_, SetupError>((name, cx.interpolate_text(value).await?))
        }))
        .await?;
        Ok(pairs.into_iter().collect())
    }
}
