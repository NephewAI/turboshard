//! The cancellation of the whole workflow run when the config lists the run's
//! event.

use turboshard_plan::{Event, RunId};

use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;

/// Tells whether the run's event is in `listed`.
pub(super) fn is_listed(
    environment: &ProcessEnvironment,
    listed: &[Event],
) -> bool {
    let event = &environment.guaranteed.event_name;
    listed.iter().any(|each| each.to_string() == *event)
}

/// Cancels the run when its event is in `listed` and returns a log suffix
/// saying so; a failed request only logs a warning.
pub(super) async fn cancel_listed_run(
    environment: &ProcessEnvironment,
    listed: &[Event],
) -> Option<String> {
    is_listed(environment, listed).then_some(())?;
    cancel_run(environment).await
}

/// Asks GitHub to cancel the run and returns the log suffix saying so; a failed
/// request only logs a warning.
pub(super) async fn cancel_run(
    environment: &ProcessEnvironment,
) -> Option<String> {
    let run = &environment.guaranteed;
    ask_github_to_cancel(environment, run.run_id)
        .await
        .inspect_err(|error| tracing::warn!(%error, "couldn't cancel the run"))
        .ok()?;
    Some(format!(
        " · cancelling run {} ({})",
        run.run_id.0, run.event_name
    ))
}

/// Asks GitHub to cancel the run.
async fn ask_github_to_cancel(
    environment: &ProcessEnvironment,
    run: RunId,
) -> eyre::Result<()> {
    let github = GitHubClient::try_from(environment)?;
    Ok(github.cancel_run(run).await?)
}
