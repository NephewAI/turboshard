//! One setup's run: what its expressions read and how processes run.

use crate::environment::VarName;
use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use turboshard_plan::{CapName, EnvVar};

use super::{ActionInfo, Frame, Shared};
use crate::actions::setups::context::ProcessEnv;
use crate::actions::setups::expr::{ExprContext, Status, build_object};
use crate::actions::setups::failure::RunError;
use crate::actions::setups::files::{Finish, Process, StepEffects, StepFiles};
use crate::actions::setups::log::Log;
use crate::actions::setups::scope::{ScopeCell, StepRecord};

/// One setup's run.
pub(crate) struct Run {
    /// What the shard shares.
    pub(crate) shared: Arc<Shared>,
    /// The capability.
    pub(crate) capability: CapName,
    /// Its env and path.
    pub(crate) scope: ScopeCell,
    /// Its output so far.
    pub(crate) log: Log,
}

impl Run {
    /// What expressions at `frame` read, judging `success()` by `status`.
    pub(crate) fn expr(&self, frame: &Frame, status: Status) -> ExprContext {
        let effects = Shared::lock(&self.scope).view();
        let contexts = &self.shared.contexts;
        let github = match &frame.action {
            Some(action) => action.github(&self.shared.github),
            None => self.shared.github.clone(),
        };
        let named = [
            ("github", github),
            ("runner", self.shared.runner.clone()),
            ("env", contexts.env_value(&effects)),
            ("matrix", contexts.matrix.clone()),
            ("steps", StepRecord::context(&Shared::lock(&frame.steps))),
        ];
        let inputs =
            frame.inputs.iter().map(|inputs| ("inputs", inputs.clone()));
        ExprContext {
            contexts: build_object(named.into_iter().chain(inputs)),
            status,
            workspace: contexts.workspace.clone(),
            client: Arc::clone(&self.shared.expressions),
        }
    }

    /// The environment of a process: the run's, the setups', then the step's.
    pub(crate) fn process_env(
        &self,
        frame: &Frame,
        step_env: &[(EnvVar, String)],
        files: &StepFiles,
    ) -> ProcessEnv {
        let effects = Shared::lock(&self.scope).view();
        let mut env = self.shared.contexts.process_env(&effects);
        let given = frame.env.iter().chain(step_env);
        env.extend(given.map(|(k, v)| {
            (VarName::from(k.to_string()), String::from(v.as_str()))
        }));
        env.extend(files.variables().map(|(k, v)| (VarName::from(k), v)));
        env.extend(
            frame
                .action
                .iter()
                .flat_map(ActionInfo::variables)
                .map(|(name, value)| (VarName::from(name), value)),
        );
        env
    }

    /// Runs a process, folding what it printed and wrote into the setup.
    pub(crate) async fn exec(
        &mut self,
        files: StepFiles,
        process: Process,
        label: &str,
    ) -> Result<StepEffects, RunError> {
        let finish = files.run(process).await;
        let read = files.read().await?;
        self.log.raw(&read.printed);
        self.absorb(&read).await;
        match finish? {
            Finish::Passed => Ok(read),
            Finish::Failed(status) => Err(RunError::Exit {
                step: label.to_owned(),
                status,
            }),
        }
    }

    /// Adds a step's env and path to the setup's, its summary to the real one.
    async fn absorb(&self, read: &StepEffects) {
        Shared::lock(&self.scope).own.layer(&read.effects);
        let Some(path) = &self.shared.contexts.summary else {
            return;
        };
        if read.summary.is_empty() {
            return;
        }
        let opened = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .await;
        if let Ok(mut file) = opened {
            file.write_all(read.summary.as_bytes()).await.ok();
        }
    }
}
