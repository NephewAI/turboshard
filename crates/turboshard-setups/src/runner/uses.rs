//! This module runs a `uses:` step by finding the action and running it by its
//! kind.

use std::path::PathBuf;
use turboshard_config::StepId;
use turboshard_config::StepInput;

use futures::future::try_join_all;
use github_actions_models::action::Runs;

use super::composite::CompositeAction;
use super::{ActionInfo, ActionInputs, SetupRun, SetupStep, StepOutputs};
use crate::InvalidSetupError;
use crate::SetupError;
use crate::check::recipe::ActionTarget;
use crate::fetch::RemoteAction;
use crate::fetch::RepoSlug;
use crate::runner::dir::ActionDir;

/// The `runs.using` values that name a JavaScript action in the runner.
const NODE_RUNTIMES: [&str; 4] = ["node12", "node16", "node20", "node24"];

/// A `uses:` step.
pub(super) struct UsesStep<'a> {
    /// The step that is being run.
    pub(super) step: &'a SetupStep<'a>,
    /// The id of the step, or `None` when it has none.
    pub(super) id: Option<&'a StepId>,
    /// What the `uses` points at.
    pub(super) target: &'a ActionTarget,
    /// The inputs that the step gives, as names with texts.
    pub(super) with: &'a [(String, String)],
}

impl UsesStep<'_> {
    /// Finds the action and runs it by its kind.
    pub(super) async fn run_uses(
        &self,
        run: &mut SetupRun,
    ) -> Result<StepOutputs, SetupError> {
        let dir = Self::locate_action(run, self.target).await?;
        let action = ActionDir::read_action_file(&dir)?;
        let inputs = self.collect_action_inputs(&action).await?;
        let info =
            ActionInfo::from_uses(self.id, self.target, action.dir.clone());
        self.dispatch_action(run, &action, &info, inputs).await
    }

    /// Collects the inputs that the action sees, which are its defaults
    /// followed by what `with` gave.
    async fn collect_action_inputs(
        &self,
        action: &ActionDir,
    ) -> Result<ActionInputs, SetupError> {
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
                Ok::<_, SetupError>((name, value))
            },
        ))
        .await?;
        Ok(pairs
            .into_iter()
            .map(|(name, value)| (StepInput::from(name), value))
            .collect())
    }

    /// Finds where the action's files are, downloading the action if need be.
    async fn locate_action(
        run: &SetupRun,
        target: &ActionTarget,
    ) -> Result<PathBuf, SetupError> {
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

    /// Tells whether `using` names a Node runtime that the runner runs, with
    /// any letter case. The runner runs them all on its newest Node.
    fn is_node_runtime(using: &str) -> bool {
        NODE_RUNTIMES
            .iter()
            .any(|name| using.eq_ignore_ascii_case(name))
    }

    /// Runs an action by its kind: composite, JavaScript or Docker.
    async fn dispatch_action(
        &self,
        run: &mut SetupRun,
        action: &ActionDir,
        info: &ActionInfo,
        inputs: ActionInputs,
    ) -> Result<StepOutputs, SetupError> {
        let named = self.target.to_string();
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
            Runs::JavaScript(js) if Self::is_node_runtime(&js.using) => {
                run.run_node(self.step, js, info, inputs).await
            }
            Runs::JavaScript(js) => Err(InvalidSetupError::Unsupported {
                reason: format!(
                    "'using: {}' is not supported, use 'docker', 'node12', \
                     'node16', 'node20' or 'node24' instead.",
                    js.using
                ),
            }
            .into()),
            Runs::Docker(_) => {
                Err(InvalidSetupError::Docker { action: named }.into())
            }
        }
    }
}
