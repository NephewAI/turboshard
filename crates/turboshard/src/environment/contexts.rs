//! The run, the runner and the expression helper, from the variables.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_setups::{
    ExpressionHelper, RunContext, RunNumber, RunnerContext, RunnerDebug,
};

use super::EnvironmentError;
use super::captured_vars::CapturedVars;
use super::known_var::KnownVar;

impl CapturedVars {
    /// The run the `GITHUB_*` variables describe.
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
            workspace: self.read_path(KnownVar::WORKSPACE),
        })
    }

    /// The runner the `RUNNER_*` variables describe.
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

    /// The helper the launcher names, or none when it names neither.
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
mod tests;
