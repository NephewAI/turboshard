//! The lookup of the jobs that other unfinished runs of a workflow have queued
//! for a runner.

use camino::Utf8Path;
use futures::future::try_join_all;
use jiff::Timestamp;
use octocrab::models::RunId as GitHubRunId;
use serde::Serialize;
use turboshard_plan::{Label, QueuedJob, RunId};

use super::paging::{PageQuery, collect_pages};
use super::segment::PathSegment;
use super::wire::{WireJob, WireOpenRuns};
use super::{GitHubClient, GitHubError};

/// The most other unfinished runs whose jobs are read.
const MOST_OPEN_RUNS: usize = 30;

/// The `status` value of a finished run.
const COMPLETED: &str = "completed";

/// The `status` value of a job that no runner has taken.
const QUEUED: &str = "queued";

/// The query string of the one page of runs that is read.
#[derive(Serialize)]
struct RecentRunFilters {
    /// Only runs created at or after this moment, as `>=` and a UTC time.
    created: String,
    /// How many runs the page holds.
    per_page: u8,
}

/// The query string of one page of a run's jobs.
#[derive(Serialize)]
struct LatestJobFilters {
    /// Only the jobs of the run's latest attempt.
    filter: &'static str,
    /// The page number and size.
    #[serde(flatten)]
    page: PageQuery,
}

impl GitHubClient {
    /// # Queued Jobs
    ///
    /// Lists the jobs that other unfinished runs of `workflow`, created at or
    /// after `since`, have queued, in the order of those runs. The run `own` is
    /// left out. Only the newest 100 runs are looked at, and more than 30
    /// unfinished ones fail the call, because the queue can then not be known.
    pub async fn queued_jobs(
        &self,
        workflow: &Utf8Path,
        since: Timestamp,
        own: RunId,
    ) -> Result<Vec<QueuedJob>, GitHubError> {
        let open = self.list_open_runs(workflow, since, own).await?;
        let jobs =
            try_join_all(open.into_iter().map(|run| self.list_queued(run)))
                .await?;
        Ok(jobs.into_iter().flatten().collect())
    }

    /// Lists the unfinished runs of `workflow` since `since`, but not `own`.
    async fn list_open_runs(
        &self,
        workflow: &Utf8Path,
        since: Timestamp,
        own: RunId,
    ) -> Result<Vec<GitHubRunId>, GitHubError> {
        let workflow = PathSegment(workflow.as_str());
        let path =
            format!("/repos/{}/actions/workflows/{workflow}/runs", self.repo);
        let filters = RecentRunFilters {
            created: format!(">={}", since.strftime("%Y-%m-%dT%H:%M:%SZ")),
            per_page: 100,
        };
        let listed: WireOpenRuns = self.octo.get(path, Some(&filters)).await?;
        let open: Vec<_> = listed
            .workflow_runs
            .into_iter()
            .filter(|run| run.status.as_deref() != Some(COMPLETED))
            .filter(|run| run.id.0 != own.0)
            .map(|run| run.id)
            .collect();
        if open.len() > MOST_OPEN_RUNS {
            return Err(GitHubError::TooManyOpenRuns);
        }
        Ok(open)
    }

    /// Lists the jobs of the latest attempt of `run` that are still queued.
    async fn list_queued(
        &self,
        run: GitHubRunId,
    ) -> Result<Vec<QueuedJob>, GitHubError> {
        let path = format!("/repos/{}/actions/runs/{run}/jobs", self.repo);
        let path = &path;
        let jobs = collect_pages(
            None,
            |page| {
                let filters = LatestJobFilters {
                    filter: "latest",
                    page: PageQuery::from(page),
                };
                self.get_chunk::<WireJob>(path, filters)
            },
            |job| job.id,
            |job| job.status == QUEUED,
        )
        .await?;
        Ok(jobs
            .into_iter()
            .map(|job| QueuedJob {
                labels: job.labels.into_iter().map(Label::from).collect(),
            })
            .collect())
    }
}
