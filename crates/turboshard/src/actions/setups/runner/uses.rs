//! A `uses:` step: find the action, then run it by its kind.

use std::path::PathBuf;

use github_actions_models::action::Runs;

use super::composite::CompositeAction;
use super::{ActionInfo, Inputs, Outputs, Run, Step};
use crate::actions::api::RepoSlug;
use crate::actions::setups::action::ActionDir;
use crate::actions::setups::expr::ExprText;
use crate::actions::setups::failure::RunError;
use crate::actions::setups::fetch::Remote;
use crate::actions::setups::node::NodeRuntime;
use crate::actions::setups::spec::{StepId, Target};
use crate::actions::setups::stepspec::Used;
use crate::environment::{InputName, InputValue};

/// A `uses:` step.
pub(super) struct Uses<'a> {
    /// The step being run.
    pub(super) step: &'a Step<'a>,
    /// Its id, when it has one.
    pub(super) id: Option<&'a StepId>,
    /// The action it names.
    pub(super) used: &'a Used,
    /// The inputs it gives.
    pub(super) with: &'a [(InputName, ExprText)],
}

impl Uses<'_> {
    /// Finds the action, then runs it by kind.
    pub(super) async fn run(&self, run: &mut Run) -> Result<Outputs, RunError> {
        let target = self.used.target.clone()?;
        let dir = Self::locate(run, &target).await?;
        let action = ActionDir::read(&dir)?;
        let inputs = self.inputs(&action)?;
        let info = ActionInfo::of(self.id, &target, action.dir.clone());
        self.dispatch(run, &action, &info, inputs).await
    }

    /// The inputs an action sees: its defaults, then what `with` gave.
    fn inputs(&self, action: &ActionDir) -> Result<Inputs, RunError> {
        let cx = self.step.cx;
        let mut inputs = Inputs::new();
        for (name, input) in &action.action.inputs {
            if let Some(default) = &input.default {
                inputs.insert(
                    InputName::from(name.as_str()),
                    InputValue::from(cx.interpolate(default)?),
                );
            }
        }
        for (name, text) in self.with {
            let value = cx.interpolate(text.as_ref())?;
            inputs.insert(name.clone(), InputValue::from(value));
        }
        Ok(inputs)
    }

    /// Where an action's files are, downloading it if need be.
    async fn locate(run: &Run, target: &Target) -> Result<PathBuf, RunError> {
        let contexts = &run.shared.contexts;
        Ok(match target {
            Target::Local(path) => contexts.workspace.join(path.path()),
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
                path.as_ref().map_or(root.clone(), |p| root.join(p.path()))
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
        let named = &self.used.text;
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
                Err(error) => Err(RunError::Runtime {
                    action: named.clone(),
                    using: error.using,
                }),
            },
            Runs::Docker(_) => Err(RunError::Docker {
                action: named.clone(),
            }),
        }
    }
}
