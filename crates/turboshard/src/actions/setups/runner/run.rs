//! One setup's run: what its expressions read and how processes run.

use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use turboshard_plan::{CapName, EnvVar};

use super::{Frame, Shared};
use crate::actions::setups::context::ProcessEnv;
use crate::actions::setups::expr::{ExprContext, Status, Value};
use crate::actions::setups::failure::RunError;
use crate::actions::setups::files::{Finish, Process, StepEffects, StepFiles};
use crate::actions::setups::log::Log;
use crate::actions::setups::scope::{ScopeCell, StepRecord};
use crate::actions::setups::spec::StepId;
use crate::environment::{VarName, VarValue};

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
        let github = match &frame.action_path {
            Some(path) => self
                .shared
                .github
                .with("action_path", Value::text(&path.display())),
            None => self.shared.github.clone(),
        };
        ExprContext {
            github,
            runner: self.shared.runner.clone(),
            env: contexts.env_value(&effects),
            matrix: contexts.matrix.clone(),
            steps: StepRecord::context(&Shared::lock(&frame.steps)),
            inputs: frame.inputs.clone(),
            status,
            workspace: contexts.workspace.clone(),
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
            (VarName::from(k.to_string()), VarValue::from(v.as_str()))
        }));
        env.extend(
            files
                .variables()
                .map(|(k, v)| (VarName::from(k), VarValue::from(v))),
        );
        if let Some(path) = &frame.action_path {
            let value = VarValue::from(path.display().to_string());
            env.insert(VarName::from("GITHUB_ACTION_PATH"), value);
        }
        env
    }

    /// Runs a process, folding what it printed and wrote into the setup.
    pub(crate) async fn exec(
        &mut self,
        files: StepFiles,
        process: Process,
        label: &StepId,
    ) -> Result<StepEffects, RunError> {
        let finish = files.run(process).await;
        let read = files.read().await?;
        self.log.raw(&read.printed);
        self.absorb(&read).await;
        match finish? {
            Finish::Passed => Ok(read),
            Finish::Failed(status) => Err(RunError::Exit {
                step: label.clone(),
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
