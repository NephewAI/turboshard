//! GitHub's REST API over octocrab: retries, paging and newtypes.

use http::Method;
use octocrab::Octocrab;
use octocrab::models::RunnerGroupId;
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use url::form_urlencoded::Serializer;

use client::Stack;
use paging::{Chunk, Pages, Want};
use request::Limit;

mod client;
mod error;
pub mod fleet;
mod ids;
mod model;
mod paging;
pub mod recent;
mod request;
mod wire;

#[cfg(test)]
mod tests;

pub use error::{BodyError, GitHubError};
pub use ids::{
    ApiUrl, BackoffStart, Branch, Deadline, EventName, GitRef, HttpStatus,
    NewestRuns, Owner, RepoName, RepoSlug, RetryAfter, RunAttempt, RunId,
    RunnerGroupName, RunnerLabel, RunnerName, SlugError, Token, WorkflowPath,
};
pub use model::{
    Activity, Presence, RunQuery, RunStatus, Runner, RunnerState, UpdatedAt,
    WorkflowRun, Zipball,
};

/// What a path segment keeps: unreserved characters.
const SEGMENT: &AsciiSet =
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

/// A repository's view of GitHub's REST API, signed in with one token.
#[derive(Clone)]
pub struct GitHub {
    /// octocrab's client, which holds the connection pool.
    octo: Octocrab,
    /// The repository this run belongs to.
    repo: RepoSlug,
    /// The first wait between retries.
    backoff: BackoffStart,
}

impl std::fmt::Debug for GitHub {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.debug_struct("GitHub")
            .field("repo", &self.repo)
            .finish_non_exhaustive()
    }
}

/// A path segment, percent-encoded.
fn seg(text: &str) -> String {
    utf8_percent_encode(text, SEGMENT).to_string()
}

impl GitHub {
    /// A client for `repo` at `url`, retrying with the production backoff.
    pub fn new(
        url: &ApiUrl,
        repo: RepoSlug,
        token: Token,
    ) -> Result<Self, GitHubError> {
        Self::with_backoff(url, repo, token, BackoffStart::PRODUCTION)
    }

    /// A client whose retries start their backoff at `backoff`.
    pub fn with_backoff(
        url: &ApiUrl,
        repo: RepoSlug,
        token: Token,
        backoff: BackoffStart,
    ) -> Result<Self, GitHubError> {
        let octo = Stack::build(url)?.user_access_token(token.0)?;
        Ok(Self {
            octo,
            repo,
            backoff,
        })
    }

    /// The same connection pool, for another repository.
    #[must_use]
    pub fn for_repo(&self, repo: RepoSlug) -> Self {
        Self {
            repo,
            ..self.clone()
        }
    }

    /// The same connection pool, signed in with another token.
    pub fn with_token(&self, token: Token) -> Result<Self, GitHubError> {
        Ok(Self {
            octo: self.octo.user_access_token(token.0)?,
            ..self.clone()
        })
    }

    /// The repository this run belongs to.
    #[must_use]
    pub fn repo(&self) -> &RepoSlug {
        &self.repo
    }

    /// One page of a list, decoded as `T`.
    async fn page<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        page: u32,
    ) -> Result<T, GitHubError> {
        let joined = if path.contains('?') { '&' } else { '?' };
        let per = Pages::PER_PAGE;
        let path = format!("{path}{joined}per_page={per}&page={page}");
        let body = self.fetch(Method::GET, &path, Limit::Api).await?;
        Ok(serde_json::from_slice(&body)?)
    }

    /// The runners of an organization's runner group, found by its name.
    pub async fn runner_group_runners(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<Vec<Runner>, GitHubError> {
        let id = self.runner_group_id(org, group).await?;
        let path =
            format!("/orgs/{}/actions/runner-groups/{id}/runners", seg(&org.0));
        self.runners_at(&path).await
    }

    /// The runners registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<Runner>, GitHubError> {
        let RepoSlug { owner, name } = &self.repo;
        let path = format!(
            "/repos/{}/{}/actions/runners",
            seg(&owner.0),
            seg(&name.0)
        );
        self.runners_at(&path).await
    }

    /// Every runner a runner listing at `path` holds.
    async fn runners_at(&self, path: &str) -> Result<Vec<Runner>, GitHubError> {
        let runners = Pages::collect(
            Want::All,
            |page| async move {
                let list: wire::Runners = self.page(path, page).await?;
                Chunk::new(list.runners, list.total_count)
            },
            |runner| runner.id,
            |_| true,
        )
        .await?;
        Ok(runners.into_iter().map(Runner::from).collect())
    }

    /// The id of the runner group `group`, the organization's own over an inherited one.
    async fn runner_group_id(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<RunnerGroupId, GitHubError> {
        let path = format!("/orgs/{}/actions/runner-groups", seg(&org.0));
        let groups = Pages::collect(
            Want::All,
            |page| {
                let path = &path;
                async move {
                    let list: wire::Groups = self.page(path, page).await?;
                    Chunk::new(list.runner_groups, list.total_count)
                }
            },
            |found| found.id,
            |found| found.name == group.0,
        )
        .await?;
        groups
            .into_iter()
            .min_by_key(|found| found.inherited)
            .map(|found| found.id)
            .ok_or_else(|| GitHubError::NoSuchRunnerGroup(group.clone()))
    }

    /// The runs of one workflow file that match `query`, from this repository's own code.
    pub async fn workflow_runs(
        &self,
        query: &RunQuery,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let want = query
            .newest
            .map_or(Want::All, |newest| Want::AtLeast(usize::from(newest.0)));
        // A fork's pull request has the fork's `main` as its `head_branch`, so `branch` alone passes it.
        let path = self.runs_path(query);
        let runs = Pages::collect(
            want,
            |page| {
                let path = &path;
                async move {
                    let list: wire::Runs = self.page(path, page).await?;
                    Chunk::new(list.workflow_runs, list.total_count)
                }
            },
            |run| run.id,
            |run| run.is_from(&self.repo),
        )
        .await?;
        Ok(runs.into_iter().map(WorkflowRun::from).collect())
    }

    /// The listing's path: the workflow's own runs, with the query's filters.
    fn runs_path(&self, query: &RunQuery) -> String {
        let RepoSlug { owner, name } = &self.repo;
        let mut filters = Serializer::new(String::new());
        if let Some(branch) = &query.branch {
            filters.append_pair("branch", &branch.0);
        }
        if let Some(event) = &query.event {
            filters.append_pair("event", &event.0);
        }
        if let Some(status) = query.status {
            filters.append_pair("status", status.filter());
        }
        format!(
            "/repos/{}/{}/actions/workflows/{}/runs?{}",
            seg(&owner.0),
            seg(&name.0),
            seg(&query.workflow.0),
            filters.finish()
        )
    }

    /// One workflow run, in its current attempt.
    pub async fn workflow_run(
        &self,
        run: RunId,
        deadline: Deadline,
    ) -> Result<WorkflowRun, GitHubError> {
        let RepoSlug { owner, name } = &self.repo;
        let path = format!(
            "/repos/{}/{}/actions/runs/{}",
            seg(&owner.0),
            seg(&name.0),
            run.0
        );
        let body = deadline
            .run(self.fetch(Method::GET, &path, Limit::Api))
            .await?;
        Ok(serde_json::from_slice::<wire::Listed>(&body)?.into())
    }

    /// Asks GitHub to cancel a workflow run, which a 409 says is already done.
    pub async fn cancel_run(
        &self,
        run: RunId,
        deadline: Deadline,
    ) -> Result<(), GitHubError> {
        let RepoSlug { owner, name } = &self.repo;
        let path = format!(
            "/repos/{}/{}/actions/runs/{}/cancel",
            seg(&owner.0),
            seg(&name.0),
            run.0
        );
        // After a retried POST, a 409 means the first one got through.
        let sent = deadline.run(self.fetch(Method::POST, &path, Limit::Api));
        match sent.await {
            Ok(_) | Err(GitHubError::Status(HttpStatus(409))) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// A repository's archive at a commit or other ref.
    pub async fn zipball(
        &self,
        repo: &RepoSlug,
        at: &GitRef,
        deadline: Deadline,
    ) -> Result<Zipball, GitHubError> {
        let path = format!(
            "/repos/{}/{}/zipball/{}",
            seg(&repo.owner.0),
            seg(&repo.name.0),
            seg(&at.0)
        );
        let bytes = deadline
            .run(self.fetch(Method::GET, &path, Limit::Zipball))
            .await?;
        Ok(Zipball(bytes))
    }
}
