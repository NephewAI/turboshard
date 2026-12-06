//! Cancelling the run when the config lists its event.

use std::time::Duration;

use turboshard_plan::{Event, RunId};

use super::RunError;
use crate::actions::api::GitHubClient;
use crate::environment::ProcessEnvironment;

/// How long cancelling the run may take.
const LIMIT: Duration = Duration::from_secs(30);

/// Cancels the run when its event is in `listed`, and says so; a failure warns.
pub(super) async fn cancel_listed_run(
    environment: &ProcessEnvironment,
    listed: &[Event],
) -> Option<String> {
    let run = &environment.run;
    let (event, id) = (run.event_name.as_ref()?, run.run_id?);
    let wanted = listed.iter().any(|each| each.to_string() == *event);
    wanted.then_some(())?;
    ask_github_to_cancel(environment, id)
        .await
        .inspect_err(|error| tracing::warn!(%error, "couldn't cancel the run"))
        .ok()?;
    Some(format!(" · cancelling run {} ({event})", id.0))
}

/// Asks GitHub to cancel the run.
async fn ask_github_to_cancel(
    environment: &ProcessEnvironment,
    run: RunId,
) -> Result<(), RunError> {
    let github = GitHubClient::try_from(environment)?;
    Ok(github.cancel_run(run, LIMIT).await?)
}
