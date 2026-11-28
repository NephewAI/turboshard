//! JavaScript actions: `node` on `pre`, `main` and `post`.

mod post;
mod runtime;

use std::collections::BTreeMap;
use std::path::PathBuf;

use github_actions_models::action::JavaScript;
use github_actions_models::common::If;
use turboshard_plan::EnvVar;

use super::expr::Status;
use super::failure::RunError;
use super::files::{Process, StepEffects, StepFiles};
use super::runner::{ActionInfo, Frame, Inputs, Outputs, Run, Step};
use super::spec::StepId;
use crate::actions::protocol::{EntryName, EntryValue};
use crate::environment::{VarName, VarValue};

pub use post::{PostOutcome, PostResult};

pub(crate) use post::PostStep;
pub(crate) use runtime::NodeRuntime;

/// The values `STATE_*` carry from one phase of an action to the next.
type State = BTreeMap<EntryName, EntryValue>;

/// A JavaScript action's pieces that every phase shares.
#[derive(Clone)]
pub(crate) struct NodeAction {
    /// The action's directory.
    dir: PathBuf,
    /// Its `INPUT_*` variables.
    inputs: Inputs,
    /// The level it ran at.
    frame: Frame,
    /// The env of the step that used it.
    env: Vec<(EnvVar, String)>,
    /// What to call it.
    label: StepId,
}

impl NodeAction {
    /// The `INPUT_*` variable for each input.
    fn input_env(&self) -> impl Iterator<Item = (VarName, VarValue)> + '_ {
        self.inputs.iter().map(|(name, value)| {
            let upper = name.as_ref().replace(' ', "_").to_uppercase();
            (
                VarName::from(format!("INPUT_{upper}")),
                VarValue::from(value.to_string()),
            )
        })
    }
}

impl Run {
    /// Runs a JavaScript action: `pre`, `main`, and registers `post`.
    pub(crate) async fn node(
        &mut self,
        step: &Step<'_>,
        js: &JavaScript,
        info: &ActionInfo,
        inputs: Inputs,
    ) -> Result<Outputs, RunError> {
        let action = NodeAction {
            dir: info.path().to_owned(),
            inputs,
            frame: Frame {
                action: Some(info.clone()),
                ..step.frame.clone()
            },
            env: step.env.clone(),
            label: step.label.clone(),
        };
        let mut state = State::new();
        if let Some(pre) = &js.pre {
            let run =
                self.holds(&action, js.pre_if.as_ref(), Status::Success)?;
            if run {
                self.phase(&action, pre, &mut state).await?;
            }
        }
        let main = self.phase(&action, &js.main, &mut state).await;
        if let Some(post) = &js.post {
            self.register(&action, post, js.post_if.as_ref(), state);
        }
        Ok(main?.outputs)
    }

    /// Whether a `pre-if` or `post-if` holds; absent means `always()`.
    fn holds(
        &self,
        action: &NodeAction,
        condition: Option<&If>,
        status: Status,
    ) -> Result<bool, RunError> {
        let text = match condition {
            Some(If::Bool(flag)) => flag.to_string(),
            Some(If::Expr(text)) => text.clone(),
            None => "always()".to_owned(),
        };
        Ok(self.expr(&action.frame, status).condition(&text)?)
    }

    /// Runs one `node` file of the action, keeping the state it saves.
    async fn phase(
        &mut self,
        action: &NodeAction,
        file: &str,
        state: &mut State,
    ) -> Result<StepEffects, RunError> {
        let files =
            StepFiles::create(&self.shared.contexts.temp, self.shared.next())
                .await?;
        let mut env = self.process_env(&action.frame, &action.env, &files);
        env.extend(action.input_env());
        env.extend(state.iter().map(|(k, v)| {
            (
                VarName::from(format!("STATE_{k}")),
                VarValue::from(v.to_string()),
            )
        }));
        let process = Process {
            argv: vec![
                "node".to_owned(),
                action.dir.join(file).display().to_string(),
            ],
            directory: self.shared.contexts.workspace.clone(),
            env,
        };
        let read = self.exec(files, process, &action.label).await?;
        state.extend(read.state.clone());
        Ok(read)
    }
}
