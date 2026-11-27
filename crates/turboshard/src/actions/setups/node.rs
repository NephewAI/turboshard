//! JavaScript actions: `node` on `pre`, `main` and `post`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use github_actions_models::action::JavaScript;
use github_actions_models::common::If;
use turboshard_plan::{CapName, EnvVar};

use super::action::ActionDir;
use super::expr::{ExprText, Status};
use super::failure::RunError;
use super::files::{Process, StepFiles};
use super::log::Log;
use super::runner::{Frame, Inputs, Outputs, Run, Shared, Step};
use super::scope::ScopeCell;
use super::spec::StepId;
use crate::actions::protocol::{EntryName, EntryValue};
use crate::environment::{Reason, VarName, VarValue};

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

/// A post step waiting for the end of the shard.
pub(crate) struct PostStep {
    /// The capability it belongs to.
    pub(crate) capability: CapName,
    /// The action.
    action: NodeAction,
    /// Its `post` file.
    file: String,
    /// Its `post-if`.
    condition: Option<ExprText>,
    /// What the earlier phases saved.
    state: State,
    /// The capability's env and path.
    scope: ScopeCell,
}

/// What became of a post step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostResult {
    /// It ran and passed.
    Succeeded,
    /// Its `post-if` was false.
    Skipped,
    /// It ran and failed.
    Failed(Reason),
}

/// A post step and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostOutcome {
    /// The capability it belongs to.
    pub capability: CapName,
    /// The action, as `uses` named it.
    pub action: StepId,
    /// What became of it.
    pub result: PostResult,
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
        dir: &ActionDir,
        js: &JavaScript,
        inputs: Inputs,
    ) -> Result<Outputs, RunError> {
        let action = NodeAction {
            dir: dir.dir.clone(),
            inputs,
            frame: step.frame.clone(),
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

    /// Queues the action's `post` step for the end of the shard.
    fn register(
        &self,
        action: &NodeAction,
        file: &str,
        condition: Option<&If>,
        state: State,
    ) {
        let condition = condition.map(|c| match c {
            If::Bool(flag) => ExprText::from(flag.to_string()),
            If::Expr(text) => ExprText::from(text.as_str()),
        });
        Shared::lock(&self.shared.posts).push(PostStep {
            capability: self.capability.clone(),
            action: action.clone(),
            file: file.to_owned(),
            condition,
            state,
            scope: Arc::clone(&self.scope),
        });
    }

    /// Runs one `node` file of the action, keeping the state it saves.
    async fn phase(
        &mut self,
        action: &NodeAction,
        file: &str,
        state: &mut State,
    ) -> Result<super::files::StepEffects, RunError> {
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

impl PostStep {
    /// Runs the post step if its `post-if` holds for the shard's `status`.
    pub(crate) async fn run(
        mut self,
        shared: Arc<Shared>,
        status: Status,
    ) -> PostOutcome {
        let began = Instant::now();
        let mut run = Run {
            shared: Arc::clone(&shared),
            capability: self.capability.clone(),
            scope: Arc::clone(&self.scope),
            log: Log::default(),
        };
        let result = self.execute(&mut run, status).await;
        let title = format!("post {} ({})", self.capability, self.action.label);
        shared
            .contexts
            .sink
            .put(&run.log.group(&title, began.elapsed()));
        PostOutcome {
            capability: self.capability,
            action: self.action.label,
            result,
        }
    }

    /// Judges the `post-if`, then runs the `post` file.
    async fn execute(&mut self, run: &mut Run, status: Status) -> PostResult {
        let condition = self.condition.take().map(|c| If::Expr(c.to_string()));
        match run.holds(&self.action, condition.as_ref(), status) {
            Ok(true) => {}
            Ok(false) => return PostResult::Skipped,
            Err(error) => {
                return PostResult::Failed(Reason::from(error.to_string()));
            }
        }
        match run.phase(&self.action, &self.file, &mut self.state).await {
            Ok(_) => PostResult::Succeeded,
            Err(error) => PostResult::Failed(Reason::from(error.to_string())),
        }
    }
}
