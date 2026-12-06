//! One setup's run: what its expressions read and how processes run.

use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use turboshard_plan::{CapName, EnvVar};

use super::{ActionInfo, SharedSetupState, StepFrame};
use crate::capability_scope::ScopeCell;
use crate::expr::{ConditionStatus, ExprContext};
use crate::run_error::RunError;
use crate::run_log::RunLog;
use crate::setup_contexts::ProcessEnv;
use crate::step_files::{ProcessSpec, StepEffects, StepFiles};
use serde_json::json;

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
        let mut values = json!({
            "github": github,
            "runner": self.shared.runner,
            "env": contexts.env_value(&effects),
            "matrix": contexts.matrix,
            "steps": *SharedSetupState::lock_cell(&frame.steps),
        });
        (values.as_object_mut().zip(frame.inputs.clone()))
            .into_iter()
            .for_each(|(members, inputs)| {
                members.insert("inputs".to_owned(), inputs);
            });
        ExprContext {
            contexts: values,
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
        env.extend(given.cloned());
        env.extend(files.step_variables().map(|(k, v)| (EnvVar::from(k), v)));
        env.extend(
            frame
                .action
                .iter()
                .flat_map(ActionInfo::env_variables)
                .map(|(name, value)| (EnvVar::from(name), value)),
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
        let status = finish?;
        status
            .success()
            .then_some(read)
            .ok_or_else(|| RunError::Exit {
                step: label.to_owned(),
                status: status.to_string(),
            })
    }

    /// Adds a step's env and path to the setup's, its summary to the real one.
    async fn absorb_effects(&self, read: &StepEffects) {
        SharedSetupState::lock_cell(&self.scope)
            .own
            .overlay_later(&read.exports);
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
