//! One level of steps, and the step being run at it.

use std::sync::{Arc, Mutex};

use futures::future::try_join_all;
use turboshard_plan::EnvVar;

use super::ActionInfo;
use crate::actions::setups::expr::ExprContext;
use crate::actions::setups::failure::RunError;
use crate::actions::setups::scope::StepMap;
use crate::actions::setups::spec::StepId;
use crate::actions::setups::stepspec::StepSpec;
use serde_json::Value;

/// One level of steps: the top of a setup, or a composite action's body.
#[derive(Clone)]
pub(crate) struct Frame {
    /// The results `steps.<id>` reads at this level.
    pub(crate) steps: Arc<Mutex<StepMap>>,
    /// A composite action's inputs.
    pub(crate) inputs: Option<Value>,
    /// The running action.
    pub(crate) action: Option<ActionInfo>,
    /// The env of the `uses` steps around this level.
    pub(crate) env: Vec<(EnvVar, String)>,
}

/// A step being run, with what its expressions read.
pub(crate) struct Step<'a> {
    /// What to call it.
    pub(crate) label: &'a StepId,
    /// Its level.
    pub(crate) frame: &'a Frame,
    /// What its expressions read.
    pub(crate) cx: &'a ExprContext,
    /// Its env, evaluated.
    pub(crate) env: Vec<(EnvVar, String)>,
}

impl Frame {
    /// A level with no results yet.
    pub(crate) fn top(steps: Arc<Mutex<StepMap>>) -> Self {
        Self {
            steps,
            inputs: None,
            action: None,
            env: Vec::new(),
        }
    }
}

impl<'a> Step<'a> {
    /// A step of `spec` at `frame`, with its env evaluated.
    pub(crate) async fn of(
        spec: &StepSpec,
        label: &'a StepId,
        frame: &'a Frame,
        cx: &'a ExprContext,
    ) -> Result<Self, RunError> {
        let env = try_join_all(spec.env.iter().map(|(k, v)| async move {
            Ok::<_, RunError>((k.clone(), cx.interpolate(v.as_ref()).await?))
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
