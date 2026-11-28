//! The runners of a runner group or a repository.

use octocrab::models::RunnerGroupId;

use super::paging::{Chunk, Pages, Want};
use super::segment::Segment;
use super::wire;
use super::{GitHub, GitHubError, Owner, RepoSlug, Runner, RunnerGroupName};

impl GitHub {
    /// The runners of an organization's runner group, found by its name.
    pub async fn runner_group_runners(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<Vec<Runner>, GitHubError> {
        let id = self.runner_group_id(org, group).await?;
        let org = Segment(org.as_ref());
        let path = format!("/orgs/{org}/actions/runner-groups/{id}/runners");
        self.runners_at(&path).await
    }

    /// The runners registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<Runner>, GitHubError> {
        let RepoSlug { owner, name } = &self.repo;
        let (owner, name) = (Segment(owner.as_ref()), Segment(name.as_ref()));
        let path = format!("/repos/{owner}/{name}/actions/runners");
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

    /// The id of runner group `group`, the organization's own over inherited.
    async fn runner_group_id(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<RunnerGroupId, GitHubError> {
        let org = Segment(org.as_ref());
        let path = format!("/orgs/{org}/actions/runner-groups");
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
}
