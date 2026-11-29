//! A `uses:` step: find the action, then run it by its kind.

use std::path::PathBuf;

use futures::future::try_join_all;
use github_actions_models::action::Runs;

use super::composite::CompositeAction;
use super::{ActionInfo, Inputs, Outputs, Run, Step};
use crate::actions::api::RepoSlug;
use crate::actions::setups::action::{ActionDir, ShownPath};
use crate::actions::setups::check::Problem;
use crate::actions::setups::expr::ExprText;
use crate::actions::setups::failure::RunError;
use crate::actions::setups::fetch::Remote;
use crate::actions::setups::node::NodeRuntime;
use crate::actions::setups::spec::{StepId, Target};
use crate::environment::{InputName, InputValue};

/// A `uses:` step.
pub(super) struct Uses<'a> {
    /// The step being run.
    pub(super) step: &'a Step<'a>,
    /// Its id, when it has one.
    pub(super) id: Option<&'a StepId>,
    /// What its `uses` says.
    pub(super) text: &'a StepId,
    /// The inputs it gives.
    pub(super) with: &'a [(InputName, ExprText)],
}

impl Uses<'_> {
    /// Finds the action, then runs it by kind.
    pub(super) async fn run(&self, run: &mut Run) -> Result<Outputs, RunError> {
        let target: Target = self.text.as_ref().parse()?;
        let dir = Self::locate(run, &target).await?;
        let action = ActionDir::read(&dir)?;
        let inputs = self.inputs(&action).await?;
        let info = ActionInfo::of(self.id, &target, action.dir.clone());
        self.dispatch(run, &action, &info, inputs).await
    }

    /// The inputs an action sees: its defaults, then what `with` gave.
    async fn inputs(&self, action: &ActionDir) -> Result<Inputs, RunError> {
        let cx = self.step.cx;
        let defaults =
            action.action.inputs.iter().filter_map(|(name, input)| {
                let text = input.default.as_deref()?;
                Some((InputName::from(name.as_str()), text))
            });
        let given = self
            .with
            .iter()
            .map(|(name, text)| (name.clone(), text.as_ref()));
        let pairs = try_join_all(defaults.chain(given).map(
            |(name, text)| async move {
                let value = cx.interpolate(text).await?;
                Ok::<_, RunError>((name, InputValue::from(value)))
            },
        ))
        .await?;
        Ok(pairs.into_iter().collect())
    }

    /// Where an action's files are, downloading it if need be.
    async fn locate(run: &Run, target: &Target) -> Result<PathBuf, RunError> {
        let contexts = &run.shared.contexts;
        Ok(match target {
            Target::Local(path) => contexts.workspace.join(&path.0),
            Target::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let remote = Remote {
                    slug: RepoSlug {
                        owner: owner.clone(),
                        name: repo.clone(),
                    },
                    at: at.clone(),
                    github: contexts.github.as_ref(),
                    tool_cache: contexts.runner.tool_cache.as_deref(),
                };
                let root = remote.ensure().await?;
                path.as_ref().map_or(root.clone(), |p| root.join(&p.0))
            }
        })
    }

    /// Runs an action by its kind.
    async fn dispatch(
        &self,
        run: &mut Run,
        action: &ActionDir,
        info: &ActionInfo,
        inputs: Inputs,
    ) -> Result<Outputs, RunError> {
        let named = ShownPath::from(self.text.to_string());
        match &action.action.runs {
            Runs::Composite(composite) => {
                let composite = CompositeAction {
                    step: self.step,
                    action,
                    info,
                    composite,
                };
                composite.run(run, &inputs).await
            }
            Runs::JavaScript(js) => match js.using.parse::<NodeRuntime>() {
                Ok(_) => run.node(self.step, js, info, inputs).await,
                Err(error) => {
                    Err(Problem::Runtime { using: error.using }.into())
                }
            },
            Runs::Docker(_) => Err(Problem::Docker { action: named }.into()),
        }
    }
}
