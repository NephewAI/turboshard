//! A composite action's steps and outputs.

use std::sync::{Arc, Mutex};

use github_actions_models::action::Composite;

use super::{ActionInfo, Frame, Inputs, Outputs, Run, Step};
use crate::actions::protocol::{EntryName, EntryValue, ProtocolError};
use crate::actions::setups::action::ActionDir;
use crate::actions::setups::check::Problem;
use crate::actions::setups::expr::{Status, Value};
use crate::actions::setups::failure::RunError;
use crate::actions::setups::scope::StepMap;
use crate::actions::setups::stepspec::StepSpec;

/// A composite action being run by a `uses:` step.
pub(super) struct CompositeAction<'a> {
    /// The step that uses it.
    pub(super) step: &'a Step<'a>,
    /// Where it is.
    pub(super) action: &'a ActionDir,
    /// How the runner names it.
    pub(super) info: &'a ActionInfo,
    /// Its steps.
    pub(super) composite: &'a Composite,
}

impl CompositeAction<'_> {
    /// The level its steps run at: its inputs, path and the env around it.
    fn frame(&self, inputs: &Inputs) -> Frame {
        Frame {
            steps: Arc::new(Mutex::new(StepMap::new())),
            inputs: Some(Value::object(
                inputs.iter().map(|(k, v)| (k.as_ref(), Value::text(v))),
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
    pub(super) async fn run(
        &self,
        run: &mut Run,
        inputs: &Inputs,
    ) -> Result<Outputs, RunError> {
        let local = self.frame(inputs);
        let specs = (self.composite.steps.iter())
            .map(StepSpec::from_action)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|reason| Problem::Unsupported { reason })?;
        run.steps(&specs, &local).await?;
        let cx = run.expr(&local, Status::Success);
        let mut outputs = Outputs::new();
        for (name, output) in &self.action.action.outputs {
            if let Some(value) = &output.value {
                outputs.insert(
                    name.parse::<EntryName>().map_err(ProtocolError::from)?,
                    EntryValue::from(cx.interpolate(value)?),
                );
            }
        }
        Ok(outputs)
    }
}
