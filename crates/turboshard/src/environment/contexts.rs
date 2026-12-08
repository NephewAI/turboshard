//! The readers that build the run context, the runner context and the
//! expression helper from the variables.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_setups::{
    ExpressionHelper, RunContext, RunNumber, RunnerContext, RunnerDebug,
};

use super::EnvironmentError;
use super::captured::CapturedVars;
use super::known::KnownVar;

impl CapturedVars {
    /// Builds the workflow run context from the `GITHUB_*` variables.
    pub(super) fn run_context(&self) -> Result<RunContext, EnvironmentError> {
        Ok(RunContext {
            repository: self.read_text(KnownVar::REPOSITORY),
            repository_owner: self.read_text(KnownVar::REPOSITORY_OWNER),
            actor: self.read_text(KnownVar::ACTOR),
            triggering_actor: self.read_text(KnownVar::TRIGGERING_ACTOR),
            job: self.read_text(KnownVar::JOB),
            workflow: self.read_text(KnownVar::WORKFLOW),
            run_number: self.read_parsed(KnownVar::RUN_NUMBER)?.map(RunNumber),
            base_ref: self.read_text(KnownVar::BASE_REF),
            api_url: self.read_text(KnownVar::API_URL),
            server_url: self.read_text(KnownVar::SERVER_URL),
            run_id: self.read_parsed(KnownVar::RUN_ID)?.map(RunId),
            run_attempt: self
                .read_parsed(KnownVar::RUN_ATTEMPT)?
                .map(RunAttempt),
            workflow_ref: self.read_text(KnownVar::WORKFLOW_REF),
            event_name: self.read_text(KnownVar::EVENT_NAME),
            event_path: self.read_path(KnownVar::EVENT_PATH),
            sha: self.read_text(KnownVar::SHA),
            git_ref: self.read_text(KnownVar::REF),
            ref_name: self.read_text(KnownVar::REF_NAME),
            head_ref: self.read_text(KnownVar::HEAD_REF),
            workspace: self.read_path(KnownVar::WORKSPACE).unwrap_or_default(),
        })
    }

    /// Builds the runner context from the `RUNNER_*` variables, where
    /// `RUNNER_DEBUG` of `1` turns debug on.
    pub(super) fn runner_context(
        &self,
    ) -> Result<RunnerContext, EnvironmentError> {
        let debug = self
            .get_value(KnownVar::RUNNER_DEBUG)
            .is_some_and(|v| v.as_str().trim().parse::<u8>() == Ok(1));
        Ok(RunnerContext {
            os: self.read_parsed(KnownVar::RUNNER_OS)?,
            arch: self.read_parsed(KnownVar::RUNNER_ARCH)?,
            temp: self.read_path(KnownVar::RUNNER_TEMP),
            tool_cache: self.read_path(KnownVar::RUNNER_TOOL_CACHE),
            name: self.read_text(KnownVar::RUNNER_NAME),
            debug: if debug {
                RunnerDebug::On
            } else {
                RunnerDebug::Off
            },
        })
    }

    /// Builds the expression helper from the Node path and action directory
    /// that the launcher sets, or `None` when either is missing.
    pub(super) fn expression_helper(&self) -> Option<ExpressionHelper> {
        let node = self.read_path(KnownVar::NODE)?;
        let directory = self.read_path(KnownVar::ACTION_DIR)?;
        Some(ExpressionHelper {
            node,
            script: directory.join("expressions.ts"),
        })
    }
}

#[cfg(test)]
mod contexts_tests;
