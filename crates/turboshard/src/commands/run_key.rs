//! The key a run's records are stored under, from the runner's variables.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::cache::RunKey;

use crate::environment::ProcessEnvironment;

/// The run variable that is unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't set: this isn't a GitHub Actions step")]
pub struct MissingRunVariableError(pub &'static str);

impl ProcessEnvironment {
    /// This attempt's key, or the variable the runner didn't set.
    pub(crate) fn run_key(&self) -> Result<RunKey, MissingRunVariableError> {
        let (run, missing) = (&self.run, MissingRunVariableError);
        Ok(RunKey {
            repository: run
                .repository
                .clone()
                .ok_or(missing("GITHUB_REPOSITORY"))?,
            run: RunId(run.run_id.ok_or(missing("GITHUB_RUN_ID"))?.0),
            attempt: RunAttempt(
                run.run_attempt.ok_or(missing("GITHUB_RUN_ATTEMPT"))?.0,
            ),
        })
    }
}
