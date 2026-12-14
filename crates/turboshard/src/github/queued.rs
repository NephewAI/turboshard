//! The lookup of the jobs that other unfinished runs of a workflow have queued
//! for a runner.

use camino::Utf8Path;
use futures::future::{try_join, try_join_all};
use jiff::Timestamp;
use octocrab::models::RunId as GitHubRunId;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;
use turboshard_plan::{Label, QueuedJob, RunId};

use super::paging::{PageQuery, collect_pages};
use super::segment::PathSegment;
use super::wire::{WireJob, WireOpenRuns};
use super::{GitHubClient, GitHubError};

/// The most other unfinished runs whose jobs are read.
const MOST_OPEN_RUNS: usize = 30;

/// The `status` value of a run that no runner has begun, and of a job that no
/// runner has taken.
const QUEUED: &str = "queued";

/// The `status` value of a run that some runner has begun.
const IN_PROGRESS: &str = "in_progress";

/// The query string of the one page of runs in one status that is read.
#[derive(Serialize)]
struct RecentRunFilters {
    /// Only runs in this status.
    status: &'static str,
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
    /// Lists the jobs that other queued or running runs of `workflow`, created
    /// at or after `since`, have queued, newest run first. The run `own` is
    /// left out. Each status lists only its newest 100 runs, and more than 30
    /// open runs fail the call, because the queue can then not be known.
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

    /// Lists the queued and the running runs of `workflow` since `since`, but
    /// not `own`, newest first. The two listings are asked at the same time.
    async fn list_open_runs(
        &self,
        workflow: &Utf8Path,
        since: Timestamp,
        own: RunId,
    ) -> Result<Vec<GitHubRunId>, GitHubError> {
        let (queued, running) = try_join(
            self.list_runs_in(workflow, since, QUEUED),
            self.list_runs_in(workflow, since, IN_PROGRESS),
        )
        .await?;
        let open: BTreeSet<_> = queued
            .into_iter()
            .chain(running)
            .filter(|run| run.0 != own.0)
            .map(|run| Reverse(run.0))
            .collect();
        if open.len() > MOST_OPEN_RUNS {
            return Err(GitHubError::TooManyOpenRuns);
        }
        Ok(open
            .into_iter()
            .map(|Reverse(run)| GitHubRunId(run))
            .collect())
    }

    /// Lists the runs of `workflow` in `status` that were created since
    /// `since`, on one page.
    async fn list_runs_in(
        &self,
        workflow: &Utf8Path,
        since: Timestamp,
        status: &'static str,
    ) -> Result<Vec<GitHubRunId>, GitHubError> {
        let workflow = PathSegment(workflow.as_str());
        let path =
            format!("/repos/{}/actions/workflows/{workflow}/runs", self.repo);
        let filters = RecentRunFilters {
            status,
            created: format!(">={}", since.strftime("%Y-%m-%dT%H:%M:%SZ")),
            per_page: 100,
        };
        let listed: WireOpenRuns = self.octo.get(path, Some(&filters)).await?;
        Ok(listed.workflow_runs.into_iter().map(|run| run.id).collect())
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
