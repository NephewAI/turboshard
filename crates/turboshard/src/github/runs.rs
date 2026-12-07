//! The calls that list, read and cancel workflow runs.

use std::time::Duration;

use http::StatusCode;
use serde::Serialize;
use turboshard_plan::RunId;

use super::deadline::run_with_deadline;
use super::paging::{PageQuery, collect_pages};
use super::segment::PathSegment;
use super::wire::WireListing;
use super::{GitHubClient, GitHubError, RunQuery, WorkflowRun};

/// The query string of one page of a run listing.
#[derive(Serialize)]
struct RunFilters<'a> {
    /// Only runs on this branch.
    branch: Option<&'a str>,
    /// Only runs an event started.
    event: Option<&'a str>,
    /// Only runs in this status.
    status: Option<&'a str>,
    /// The page number and size.
    #[serde(flatten)]
    page: PageQuery,
}

impl GitHubClient {
    /// # List Workflow Runs
    ///
    /// Lists the runs of one workflow file of this repository that match
    /// `query`. Runs whose code came from a fork are left out.
    pub async fn workflow_runs(
        &self,
        query: &RunQuery,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let want = query.newest.map(|newest| usize::from(newest.0));
        let workflow = PathSegment(query.workflow.as_str());
        let path =
            format!("/repos/{}/actions/workflows/{workflow}/runs", self.repo);
        let path = &path;
        // A fork's PR has the fork's `main` as `head_branch`; check the repo.
        let runs = collect_pages(
            want,
            |page| {
                let filters = RunFilters {
                    branch: query.branch.as_deref(),
                    event: query.event.as_deref(),
                    status: query.status.as_deref(),
                    page: PageQuery::from(page),
                };
                self.get_chunk(path, filters)
            },
            |run: &WireListing| run.id,
            |run| run.is_from(&self.repo),
        )
        .await?;
        Ok(runs.into_iter().map(WorkflowRun::from).collect())
    }

    /// # Get Workflow Run
    ///
    /// Reads one workflow run in its current attempt, failing when it takes
    /// longer than `deadline`.
    pub async fn workflow_run(
        &self,
        run: RunId,
        deadline: Duration,
    ) -> Result<WorkflowRun, GitHubError> {
        let path = format!("/repos/{}/actions/runs/{}", self.repo, run.0);
        let fetch = async {
            let listed: WireListing = self.octo.get(path, None::<&()>).await?;
            Ok(WorkflowRun::from(listed))
        };
        run_with_deadline(deadline, fetch).await
    }

    /// # Cancel Workflow Run
    ///
    /// Asks GitHub to cancel a workflow run. A 409 conflict answer counts as
    /// success, because it means the run is already done.
    pub async fn cancel_run(
        &self,
        run: RunId,
        deadline: Duration,
    ) -> Result<(), GitHubError> {
        let repo = &self.repo;
        let actions = self.octo.actions();
        let cancel = actions.cancel_workflow_run(
            repo.owner.to_string(),
            repo.name.to_string(),
            octocrab::models::RunId(run.0),
        );
        // After a retried POST, a 409 means the first one got through.
        run_with_deadline(deadline, async { Ok(cancel.await?) })
            .await
            .or_else(|error| match error.status_code() {
                Some(StatusCode::CONFLICT) => Ok(()),
                _ => Err(error),
            })
    }
}
