//! This module holds the run of one setup: the contexts its expressions read
//! and how its processes run.

use std::sync::Arc;

use tokio::io::AsyncWriteExt;
use tokio_util::sync::CancellationToken;
use turboshard_plan::{CapName, EnvVar};

mod expr_context;

use super::background::BackgroundSteps;
use super::{ActionInfo, SharedSetupState, StepFrame};
use crate::SetupError;
use crate::contexts::ProcessEnv;
use crate::runner::files::{ProcessSpec, StepEffects, StepFiles};
use crate::runner::log::RunLog;
use crate::runner::scope::ScopeCell;

/// The run of one setup.
pub(crate) struct SetupRun {
    /// The state that every setup of the shard shares.
    pub(crate) shared: Arc<SharedSetupState>,
    /// The capability that the setup provides.
    pub(crate) capability: CapName,
    /// The env and path of the capability.
    pub(crate) scope: ScopeCell,
    /// The output that the setup has produced so far.
    pub(crate) log: RunLog,
    /// The background steps that the setup started.
    pub(crate) background: Arc<BackgroundSteps>,
    /// The scope that the setup's post steps read, which a background step
    /// shares with the setup.
    pub(crate) post_scope: ScopeCell,
    /// Stops the setup's processes when it is cancelled.
    pub(crate) cancel: CancellationToken,
}

impl SetupRun {
    /// Creates the run of a capability's steps with an empty log.
    pub(crate) fn new(
        shared: Arc<SharedSetupState>,
        capability: CapName,
        scope: ScopeCell,
        background: Arc<BackgroundSteps>,
    ) -> Self {
        Self {
            shared,
            capability,
            post_scope: Arc::clone(&scope),
            scope,
            log: RunLog::default(),
            background,
            cancel: CancellationToken::new(),
        }
    }

    /// Builds the environment of a process from the run's variables, the
    /// setups' exports and then the step's own.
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

    /// Runs a process and folds what it printed and wrote into the setup.
    pub(crate) async fn run_process(
        &mut self,
        files: StepFiles,
        process: ProcessSpec,
        label: &str,
    ) -> Result<StepEffects, SetupError> {
        let finish = files
            .run_logged_process(
                process,
                &self.cancel,
                &self.shared.contexts.stop,
            )
            .await;
        let read = files.read_effects().await?;
        self.log.push_raw_output(&read.printed);
        self.absorb_effects(&read).await;
        let status = finish?;
        status
            .success()
            .then_some(read)
            .ok_or_else(|| SetupError::Exit {
                step: label.to_owned(),
                status: status.to_string(),
            })
    }

    /// Adds the env and path of a step to the setup's and appends its summary
    /// to the real step summary.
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
