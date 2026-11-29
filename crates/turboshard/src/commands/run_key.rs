//! Run keys, from the runner's variables or from a listed run.

use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::cache::RunKey;

use crate::actions::api::recent::RunRef;
use turboshard_setups::RunContext;

/// The run variable that is unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` isn't set: this isn't a GitHub Actions step")]
pub struct MissingRunVariable(pub &'static str);

/// Makes the keys the cache stores a run's records under.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RunKeys;

impl RunKeys {
    /// This attempt's key, or the variable the runner didn't set.
    pub(crate) fn of_context(
        run: &RunContext,
    ) -> Result<RunKey, MissingRunVariable> {
        let missing = MissingRunVariable;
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

    /// The key of another attempt of the same repository.
    pub(crate) fn of_attempt(repository: String, run: RunRef) -> RunKey {
        RunKey {
            repository,
            run: RunId(run.run.0),
            attempt: RunAttempt(run.attempt.0),
        }
    }
}
