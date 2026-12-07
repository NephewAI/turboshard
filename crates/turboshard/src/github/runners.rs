//! The lookup of the self-hosted runners of a runner group or a repository,
//! with their state.

use octocrab::models::RunnerGroupId;
use octocrab::models::actions::SelfHostedRunner;
use turboshard_plan::{Label, RunnerConnection, RunnerJobState, RunnerState};

use super::paging::{PageChunk, PageQuery, collect_pages};
use super::wire::WireGroups;
use super::{GitHubClient, GitHubError, RepoOwner};

/// The `status` value that GitHub gives a connected runner.
const ONLINE: &str = "online";

/// Reads a runner's connection, activity and labels from GitHub's answer.
fn read_runner(runner: SelfHostedRunner) -> RunnerState {
    RunnerState {
        presence: if runner.status == ONLINE {
            RunnerConnection::Online
        } else {
            RunnerConnection::Offline
        },
        activity: if runner.busy {
            RunnerJobState::Busy
        } else {
            RunnerJobState::Idle
        },
        labels: runner
            .labels
            .into_iter()
            .map(|label| Label::from(label.name))
            .collect(),
    }
}

impl GitHubClient {
    /// # Runner Group Runners
    ///
    /// Lists the runners of an organization's runner group, which is found by
    /// its name.
    pub async fn runner_group_runners(
        &self,
        org: &RepoOwner,
        group: &str,
    ) -> Result<Vec<RunnerState>, GitHubError> {
        let id = self.runner_group_id(org, group).await?;
        self.collect_runners(&format!(
            "/orgs/{org}/actions/runner-groups/{id}/runners"
        ))
        .await
    }

    /// # Repository Runners
    ///
    /// Lists the runners that are registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<RunnerState>, GitHubError> {
        self.collect_runners(&format!("/repos/{}/actions/runners", self.repo))
            .await
    }

    /// Lists every runner that the list at `path` holds, each once.
    async fn collect_runners(
        &self,
        path: &str,
    ) -> Result<Vec<RunnerState>, GitHubError> {
        let fetch = |page| {
            self.get_chunk::<SelfHostedRunner>(path, PageQuery::from(page))
        };
        let runners =
            collect_pages(None, fetch, |runner| runner.id, |_| true).await?;
        Ok(runners.into_iter().map(read_runner).collect())
    }

    /// Finds the id of runner group `group`, preferring the organization's own
    /// group over an inherited one.
    async fn runner_group_id(
        &self,
        org: &RepoOwner,
        group: &str,
    ) -> Result<RunnerGroupId, GitHubError> {
        let path = format!("/orgs/{org}/actions/runner-groups");
        let path = &path;
        let groups = collect_pages(
            None,
            |page| async move {
                let list: WireGroups =
                    self.octo.get(path, Some(&PageQuery::from(page))).await?;
                Ok(PageChunk::new(list.runner_groups, Some(list.total_count)))
            },
            |found| found.id,
            |found| found.name == group,
        )
        .await?;
        groups
            .into_iter()
            .min_by_key(|found| found.inherited)
            .map(|found| found.id)
            .ok_or_else(|| GitHubError::NoSuchRunnerGroup(group.to_owned()))
    }
}
