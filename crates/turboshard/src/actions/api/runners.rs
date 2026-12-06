//! The runners of a runner group or a repository.

use octocrab::models::RunnerGroupId;
use octocrab::models::actions::SelfHostedRunner;
use turboshard_plan::{Label, RunnerConnection, RunnerJobState, RunnerState};

use super::paging::{PageChunk, PageQuery, collect_pages};
use super::wire::WireGroups;
use super::{GitHubClient, GitHubError, RepoOwner};

/// The `status` GitHub gives a connected runner.
const ONLINE: &str = "online";

/// What a probe learns of one runner.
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
    /// The runners of an organization's runner group, found by its name.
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

    /// The runners registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<RunnerState>, GitHubError> {
        self.collect_runners(&format!("/repos/{}/actions/runners", self.repo))
            .await
    }

    /// Every runner the list at `path` holds, each once.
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

    /// The id of runner group `group`, the organization's own over inherited.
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
