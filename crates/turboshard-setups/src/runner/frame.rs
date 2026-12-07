//! This module holds one level of steps and the step being run at that level.

use std::sync::{Arc, Mutex};

use futures::future::try_join_all;
use turboshard_plan::EnvVar;

use super::ActionInfo;
use crate::SetupError;
use crate::expr::ExprContext;
use crate::runner::record::StepMap;
use crate::runner::spec::StepSpec;
use serde_json::Value;

/// One level of steps, which is either the top of a setup or the body of a
/// composite action.
#[derive(Clone)]
pub(crate) struct StepFrame {
    /// The results that `steps.<id>` reads at this level.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// The inputs of the composite action, or `None` at the top of a setup.
    pub(crate) inputs: Option<Value>,
    /// The action that is running, or `None` at the top of a setup.
    pub(crate) action: Option<ActionInfo>,
    /// The env of the `uses` steps around this level.
    pub(crate) env: Vec<(EnvVar, String)>,
}

/// A step that is being run, with what its expressions read.
pub(crate) struct SetupStep<'a> {
    /// The label that names the step in logs and errors.
    pub(crate) label: &'a String,
    /// The level that the step belongs to.
    pub(crate) frame: &'a StepFrame,
    /// The context that the step's expressions read.
    pub(crate) cx: &'a ExprContext,
    /// The env of the step, with its expressions evaluated.
    pub(crate) env: Vec<(EnvVar, String)>,
}

impl From<Arc<Mutex<StepMap>>> for StepFrame {
    /// Creates a level with no results yet, reading `steps.<id>` from these.
    fn from(steps: Arc<Mutex<StepMap>>) -> Self {
        Self {
            steps,
            inputs: None,
            action: None,
            env: Vec::new(),
        }
    }
}

impl<'a> SetupStep<'a> {
    /// Creates a step of `spec` at `frame` and evaluates its env.
    pub(crate) async fn evaluate_env(
        spec: &StepSpec,
        label: &'a String,
        frame: &'a StepFrame,
        cx: &'a ExprContext,
    ) -> Result<Self, SetupError> {
        let env = try_join_all(spec.env.iter().map(|(k, v)| async move {
            Ok::<_, SetupError>((
                k.clone(),
                cx.interpolate_text(v.as_ref()).await?,
            ))
        }))
        .await?;
        Ok(Self {
            label,
            frame,
            cx,
            env,
        })
    }
}
