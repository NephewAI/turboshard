//! One setup's run: what its expressions read and how processes run.

use crate::names::VarName;
use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use turboshard_plan::{CapName, EnvVar};

use super::{ActionInfo, SharedSetupState, StepFrame};
use crate::context::ProcessEnv;
use crate::expr::{ConditionStatus, ExprContext, build_object};
use crate::failure::RunError;
use crate::files::{ProcessFinish, ProcessSpec, StepEffects, StepFiles};
use crate::log::RunLog;
use crate::scope::{ScopeCell, StepRecord};

/// One setup's run.
pub(crate) struct SetupRun {
    /// What the shard shares.
    pub(crate) shared: Arc<SharedSetupState>,
    /// The capability.
    pub(crate) capability: CapName,
    /// Its env and path.
    pub(crate) scope: ScopeCell,
    /// Its output so far.
    pub(crate) log: RunLog,
}

impl SetupRun {
    /// What expressions at `frame` read, judging `success()` by `status`.
    pub(crate) fn build_expr_context(
        &self,
        frame: &StepFrame,
        status: ConditionStatus,
    ) -> ExprContext {
        let effects = SharedSetupState::lock_cell(&self.scope).view_as_step();
        let contexts = &self.shared.contexts;
        let github = frame.action.as_ref().map_or_else(
            || self.shared.github.clone(),
            |action| action.github_context(&self.shared.github),
        );
        let named = [
            ("github", github),
            ("runner", self.shared.runner.clone()),
            ("env", contexts.env_value(&effects)),
            ("matrix", contexts.matrix.clone()),
            (
                "steps",
                StepRecord::to_steps_context(&SharedSetupState::lock_cell(
                    &frame.steps,
                )),
            ),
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
    pub(crate) fn build_process_env(
        &self,
        frame: &StepFrame,
        step_env: &[(EnvVar, String)],
        files: &StepFiles,
    ) -> ProcessEnv {
        let effects = SharedSetupState::lock_cell(&self.scope).view_as_step();
        let mut env = self.shared.contexts.process_env(&effects);
        let given = frame.env.iter().chain(step_env);
        env.extend(given.map(|(k, v)| {
            (VarName::from(k.to_string()), String::from(v.as_str()))
        }));
        env.extend(files.step_variables().map(|(k, v)| (VarName::from(k), v)));
        env.extend(
            frame
                .action
                .iter()
                .flat_map(ActionInfo::env_variables)
                .map(|(name, value)| (VarName::from(name), value)),
        );
        env
    }

    /// Runs a process, folding what it printed and wrote into the setup.
    pub(crate) async fn run_process(
        &mut self,
        files: StepFiles,
        process: ProcessSpec,
        label: &str,
    ) -> Result<StepEffects, RunError> {
        let finish = files.run_logged_process(process).await;
        let read = files.read_effects().await?;
        self.log.push_raw_output(&read.printed);
        self.absorb_effects(&read).await;
        match finish? {
            ProcessFinish::Passed => Ok(read),
            ProcessFinish::Failed(status) => Err(RunError::Exit {
                step: label.to_owned(),
                status,
            }),
        }
    }

    /// Adds a step's env and path to the setup's, its summary to the real one.
    async fn absorb_effects(&self, read: &StepEffects) {
        SharedSetupState::lock_cell(&self.scope)
            .own
            .overlay_later(&read.effects);
        let summary = self.shared.contexts.summary.as_ref();
        let Some(path) = summary.filter(|_| !read.summary.is_empty()) else {
            return;
        };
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
