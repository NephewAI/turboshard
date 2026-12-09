//! The cancellation of the whole workflow run when a shard fails and the config
//! lists the run's event.

use turboshard_plan::{Event, RunId};

use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;

/// Cancels the run when its event is in `listed` and returns a log suffix
/// saying so; a failed request only logs a warning.
pub(super) async fn cancel_listed_run(
    environment: &ProcessEnvironment,
    listed: &[Event],
) -> Option<String> {
    let run = &environment.guaranteed;
    let event = &run.event_name;
    let wanted = listed.iter().any(|each| each.to_string() == *event);
    wanted.then_some(())?;
    ask_github_to_cancel(environment, run.run_id)
        .await
        .inspect_err(|error| tracing::warn!(%error, "couldn't cancel the run"))
        .ok()?;
    Some(format!(" · cancelling run {} ({event})", run.run_id.0))
}

/// Asks GitHub to cancel the run.
async fn ask_github_to_cancel(
    environment: &ProcessEnvironment,
    run: RunId,
) -> eyre::Result<()> {
    let github = GitHubClient::try_from(environment)?;
    Ok(github.cancel_run(run).await?)
}
