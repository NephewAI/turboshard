//! The runners of a runner group or a repository.

use octocrab::models::RunnerGroupId;
use octocrab::models::actions::SelfHostedRunner;

use super::paging::{Chunk, PageQuery, Pages, Want};
use super::wire::Groups;
use super::{GitHub, GitHubError, Owner, Runner, RunnerGroupName};

impl GitHub {
    /// The runners of an organization's runner group, found by its name.
    pub async fn runner_group_runners(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<Vec<Runner>, GitHubError> {
        let id = self.runner_group_id(org, group).await?;
        let path = format!("/orgs/{org}/actions/runner-groups/{id}/runners");
        let path = &path;
        let fetch = |page| self.get_chunk(path, PageQuery::at(page));
        Self::collect_runners(fetch).await
    }

    /// The runners registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<Runner>, GitHubError> {
        let fetch = |page| async move {
            let owner = self.repo.owner.to_string();
            let runners = self
                .octo
                .actions()
                .list_repo_self_hosted_runners(
                    owner,
                    self.repo.name.to_string(),
                )
                .per_page(Pages::PER_PAGE)
                .page(page)
                .send()
                .await;
            runners.map(Chunk::from).map_err(GitHubError::from)
        };
        Self::collect_runners(fetch).await
    }

    /// Every runner the pages `fetch` reads hold, each once.
    async fn collect_runners<Page>(
        fetch: impl FnMut(u32) -> Page,
    ) -> Result<Vec<Runner>, GitHubError>
    where
        Page: Future<Output = Result<Chunk<SelfHostedRunner>, GitHubError>>,
    {
        let runners =
            Pages::collect(Want::All, fetch, |runner| runner.id, |_| true)
                .await?;
        Ok(runners.into_iter().map(Runner::from).collect())
    }

    /// The id of runner group `group`, the organization's own over inherited.
    async fn runner_group_id(
        &self,
        org: &Owner,
        group: &RunnerGroupName,
    ) -> Result<RunnerGroupId, GitHubError> {
        let path = format!("/orgs/{org}/actions/runner-groups");
        let path = &path;
        let groups = Pages::collect(
            Want::All,
            |page| async move {
                let list: Groups =
                    self.octo.get(path, Some(&PageQuery::at(page))).await?;
                Ok(Chunk::new(list.runner_groups, Some(list.total_count)))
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
