//! This module runs JavaScript actions with `node` through their `pre`, `main`
//! and `post` files.

mod post;

use std::collections::BTreeMap;
use std::path::PathBuf;

use github_actions_models::action::JavaScript;
use github_actions_models::common::If;
use turboshard_plan::EnvVar;

use crate::SetupError;
use crate::expr::{ConditionStatus, write_condition_text};
use crate::protocol::EntryName;
use crate::runner::files::{ProcessSpec, StepEffects, StepFiles};
use crate::runner::{
    ActionInfo, ActionInputs, SetupRun, SetupStep, StepFrame, StepOutputs,
};

pub use post::{PostOutcome, PostResult};

pub(crate) use post::PostStep;

/// The values that `STATE_*` variables carry from one phase of an action to the
/// next, by name.
type StateValues = BTreeMap<EntryName, String>;

/// The pieces of a JavaScript action that every phase shares.
#[derive(Clone)]
pub(crate) struct NodeAction {
    /// The directory of the action.
    dir: PathBuf,
    /// The `INPUT_*` variables of the action, by input name.
    inputs: ActionInputs,
    /// The level of steps that the action runs at.
    frame: StepFrame,
    /// The env of the step that used the action.
    env: Vec<(EnvVar, String)>,
    /// The label that names the action in logs and errors.
    label: String,
}

impl NodeAction {
    /// Returns the `INPUT_*` variable for each input.
    fn input_env(&self) -> impl Iterator<Item = (String, String)> + '_ {
        self.inputs.iter().map(|(name, value)| {
            let upper = name.0.replace(' ', "_").to_uppercase();
            (format!("INPUT_{upper}"), value.clone())
        })
    }
}

impl SetupRun {
    /// Runs a JavaScript action by running its `pre` file, its `main` file and
    /// then queueing its `post` file.
    pub(crate) async fn run_node(
        &mut self,
        step: &SetupStep<'_>,
        js: &JavaScript,
        info: &ActionInfo,
        inputs: ActionInputs,
    ) -> Result<StepOutputs, SetupError> {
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

    /// Judges a `pre-if` or `post-if` condition, where an absent condition
    /// means `always()`.
    async fn condition_holds(
        &self,
        action: &NodeAction,
        condition: Option<&If>,
        status: ConditionStatus,
    ) -> Result<bool, SetupError> {
        let text = condition
            .map_or_else(|| "always()".to_owned(), write_condition_text);
        Ok(self
            .build_expr_context(&action.frame, status)
            .evaluate_condition(&text)
            .await?)
    }

    /// Runs one `node` file of the action and keeps the state that it saves.
    async fn run_phase(
        &mut self,
        action: &NodeAction,
        file: &str,
        state: &mut StateValues,
    ) -> Result<StepEffects, SetupError> {
        let files =
            StepFiles::create_in_temp(self.shared.contexts.runner.temp_dir()?)
                .await?;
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
            argv: self
                .shared
                .contexts
                .expressions
                .build_node_argv(&action.dir.join(file)),
            directory: self.shared.contexts.run.workspace.clone(),
            env,
        };
        let read = self.run_process(files, process, &action.label).await?;
        state.extend(read.state.clone());
        Ok(read)
    }
}
