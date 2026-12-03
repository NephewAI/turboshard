//! JavaScript actions: `node` on `pre`, `main` and `post`.

mod node_runtime;
mod post_step;

use std::collections::BTreeMap;
use std::path::PathBuf;

use github_actions_models::action::JavaScript;
use github_actions_models::common::If;
use turboshard_plan::EnvVar;

use super::expr::{ConditionStatus, write_condition_text};
use super::run_error::RunError;
use super::runner::{
    ActionInfo, ActionInputs, SetupRun, SetupStep, StepFrame, StepOutputs,
};
use super::step_files::{ProcessSpec, StepEffects, StepFiles};
use crate::protocol::EntryName;

pub use post_step::{PostOutcome, PostResult};

pub(crate) use node_runtime::NodeRuntime;
pub(crate) use post_step::PostStep;

/// The values `STATE_*` carry from one phase of an action to the next.
type StateValues = BTreeMap<EntryName, String>;

/// A JavaScript action's pieces that every phase shares.
#[derive(Clone)]
pub(crate) struct NodeAction {
    /// The action's directory.
    dir: PathBuf,
    /// Its `INPUT_*` variables.
    inputs: ActionInputs,
    /// The level it ran at.
    frame: StepFrame,
    /// The env of the step that used it.
    env: Vec<(EnvVar, String)>,
    /// What to call it.
    label: String,
}

impl NodeAction {
    /// The `INPUT_*` variable for each input.
    fn input_env(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.inputs.iter().map(|(name, value)| {
            let upper = name.0.replace(' ', "_").to_uppercase();
            (format!("INPUT_{upper}"), value.clone())
        })
    }
}

impl SetupRun {
    /// Runs a JavaScript action: `pre`, `main`, and registers `post`.
    pub(crate) async fn run_node(
        &mut self,
        step: &SetupStep<'_>,
        js: &JavaScript,
        info: &ActionInfo,
        inputs: ActionInputs,
    ) -> Result<StepOutputs, RunError> {
        let action = NodeAction {
            dir: info.action_path().to_owned(),
            inputs,
            frame: StepFrame {
                action: Some(info.clone()),
                ..step.frame.clone()
            },
            env: step.env.clone(),
            label: step.label.clone(),
        };
        let mut state = StateValues::new();
        if let Some(pre) = &js.pre {
            let run = self
                .condition_holds(
                    &action,
                    js.pre_if.as_ref(),
                    ConditionStatus::Success,
                )
                .await?;
            if run {
                self.run_phase(&action, pre, &mut state).await?;
            }
        }
        let main = self.run_phase(&action, &js.main, &mut state).await;
        if let Some(post) = &js.post {
            self.queue_post_step(&action, post, js.post_if.as_ref(), state);
        }
        Ok(main?.outputs)
    }

    /// Whether a `pre-if` or `post-if` holds; absent means `always()`.
    async fn condition_holds(
        &self,
        action: &NodeAction,
        condition: Option<&If>,
        status: ConditionStatus,
    ) -> Result<bool, RunError> {
        let text = condition
            .map_or_else(|| "always()".to_owned(), write_condition_text);
        Ok(self
            .build_expr_context(&action.frame, status)
            .evaluate_condition(&text)
            .await?)
    }

    /// Runs one `node` file of the action, keeping the state it saves.
    async fn run_phase(
        &mut self,
        action: &NodeAction,
        file: &str,
        state: &mut StateValues,
    ) -> Result<StepEffects, RunError> {
        let files =
            StepFiles::create_in_temp(&self.shared.contexts.temp).await?;
        let mut env =
            self.build_process_env(&action.frame, &action.env, &files);
        env.extend(
            action
                .input_env()
                .map(|(name, value)| (EnvVar::from(name), value)),
        );
        env.extend(
            state
                .iter()
                .map(|(k, v)| (EnvVar::from(format!("STATE_{k}")), v.clone())),
        );
        let process = ProcessSpec {
            argv: vec![
                "node".to_owned(),
                action.dir.join(file).display().to_string(),
            ],
            directory: self.shared.contexts.workspace.clone(),
            env,
        };
        let read = self.run_process(files, process, &action.label).await?;
        state.extend(read.state.clone());
        Ok(read)
    }
}
