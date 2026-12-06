//! A `uses:` step: find the action, then run it by its kind.

use std::path::PathBuf;
use turboshard_config::StepId;
use turboshard_config::StepInput;

use futures::future::try_join_all;
use github_actions_models::action::Runs;

use super::composite_action::CompositeAction;
use super::{ActionInfo, ActionInputs, SetupRun, SetupStep, StepOutputs};
use crate::action_dir::ActionDir;
use crate::check::InvalidSetupError;
use crate::fetch::RemoteAction;
use crate::fetch::RepoSlug;
use crate::node_action::NodeRuntime;
use crate::run_error::RunError;
use crate::setup_recipe::ActionTarget;

/// A `uses:` step.
pub(super) struct UsesStep<'a> {
    /// The step being run.
    pub(super) step: &'a SetupStep<'a>,
    /// Its id, when it has one.
    pub(super) id: Option<&'a StepId>,
    /// What its `uses` says.
    pub(super) text: &'a String,
    /// The inputs it gives.
    pub(super) with: &'a [(String, String)],
}

impl UsesStep<'_> {
    /// Finds the action, then runs it by kind.
    pub(super) async fn run_uses(
        &self,
        run: &mut SetupRun,
    ) -> Result<StepOutputs, RunError> {
        let target: ActionTarget = self.text.as_str().parse()?;
        let dir = Self::locate_action(run, &target).await?;
        let action = ActionDir::read_action_file(&dir)?;
        let inputs = self.collect_action_inputs(&action).await?;
        let info = ActionInfo::from_uses(self.id, &target, action.dir.clone());
        self.dispatch_action(run, &action, &info, inputs).await
    }

    /// The inputs an action sees: its defaults, then what `with` gave.
    async fn collect_action_inputs(
        &self,
        action: &ActionDir,
    ) -> Result<ActionInputs, RunError> {
        let cx = self.step.cx;
        let defaults =
            action.action.inputs.iter().filter_map(|(name, input)| {
                let text = input.default.as_deref()?;
                Some((String::from(name.as_str()), text))
            });
        let given = self
            .with
            .iter()
            .map(|(name, text)| (name.clone(), text.as_ref()));
        let pairs = try_join_all(defaults.chain(given).map(
            |(name, text)| async move {
                let value = cx.interpolate_text(text).await?;
                Ok::<_, RunError>((name, value))
            },
        ))
        .await?;
        Ok(pairs
            .into_iter()
            .map(|(name, value)| (StepInput::from(name), value))
            .collect())
    }

    /// Where an action's files are, downloading it if need be.
    async fn locate_action(
        run: &SetupRun,
        target: &ActionTarget,
    ) -> Result<PathBuf, RunError> {
        let contexts = &run.shared.contexts;
        Ok(match target {
            ActionTarget::Local(path) => contexts.workspace.join(path),
            ActionTarget::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let remote = RemoteAction {
                    slug: RepoSlug {
                        owner: owner.clone(),
                        name: repo.clone(),
                    },
                    at: at.clone(),
                    zipballs: contexts.zipballs.as_deref(),
                    tool_cache: contexts.runner.tool_cache.as_deref(),
                };
                let root = remote.ensure_checkout().await?;
                path.as_ref().map_or(root.clone(), |p| root.join(p))
            }
        })
    }

    /// Runs an action by its kind.
    async fn dispatch_action(
        &self,
        run: &mut SetupRun,
        action: &ActionDir,
        info: &ActionInfo,
        inputs: ActionInputs,
    ) -> Result<StepOutputs, RunError> {
        let named = self.text.clone();
        match &action.action.runs {
            Runs::Composite(composite) => {
                let composite = CompositeAction {
                    step: self.step,
                    action,
                    info,
                    composite,
                };
                composite.run_composite(run, &inputs).await
            }
            Runs::JavaScript(js) => match js.using.parse::<NodeRuntime>() {
                Ok(_) => run.run_node(self.step, js, info, inputs).await,
                Err(error) => {
                    Err(InvalidSetupError::Runtime { using: error.using }
                        .into())
                }
            },
            Runs::Docker(_) => {
                Err(InvalidSetupError::Docker { action: named }.into())
            }
        }
    }
}
