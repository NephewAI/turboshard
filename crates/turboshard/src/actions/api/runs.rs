//! Workflow runs: listed, read and cancelled.

use http::Method;
use url::form_urlencoded::Serializer;

use super::limit::Limit;
use super::paging::{Chunk, Pages, Want};
use super::segment::Segment;
use super::wire;
use super::{
    Deadline, GitHub, GitHubError, HttpStatus, RepoSlug, RunId, RunQuery,
    WorkflowRun,
};

impl GitHub {
    /// The runs of one workflow file that match `query`, of this repository.
    pub async fn workflow_runs(
        &self,
        query: &RunQuery,
    ) -> Result<Vec<WorkflowRun>, GitHubError> {
        let want = query
            .newest
            .map_or(Want::All, |newest| Want::AtLeast(usize::from(newest.0)));
        // A fork's PR has the fork's `main` as `head_branch`; check the repo.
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
        let (owner, name) = (Segment(owner.as_ref()), Segment(name.as_ref()));
        let workflow = Segment(&query.workflow.0);
        let filters = filters.finish();
        format!(
            "/repos/{owner}/{name}/actions/workflows/{workflow}/runs?{filters}"
        )
    }

    /// One workflow run, in its current attempt.
    pub async fn workflow_run(
        &self,
        run: RunId,
        deadline: Deadline,
    ) -> Result<WorkflowRun, GitHubError> {
        let RepoSlug { owner, name } = &self.repo;
        let (owner, name) = (Segment(owner.as_ref()), Segment(name.as_ref()));
        let path = format!("/repos/{owner}/{name}/actions/runs/{}", run.0);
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
        let (owner, name) = (Segment(owner.as_ref()), Segment(name.as_ref()));
        let path =
            format!("/repos/{owner}/{name}/actions/runs/{}/cancel", run.0);
        // After a retried POST, a 409 means the first one got through.
        let sent = deadline.run(self.fetch(Method::POST, &path, Limit::Api));
        match sent.await {
            Ok(_) | Err(GitHubError::Status(HttpStatus(409))) => Ok(()),
            Err(error) => Err(error),
        }
    }
}
