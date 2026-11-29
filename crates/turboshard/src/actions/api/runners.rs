//! The runners of a runner group or a repository.

use octocrab::models::RunnerGroupId;
use octocrab::models::actions::SelfHostedRunner;

use super::paging::{PageChunk, PageCollector, PageGoal, PageQuery};
use super::wire::WireGroups;
use super::{GitHubClient, GitHubError, RepoOwner, RunnerRecord};

impl GitHubClient {
    /// The runners of an organization's runner group, found by its name.
    pub async fn runner_group_runners(
        &self,
        org: &RepoOwner,
        group: &str,
    ) -> Result<Vec<RunnerRecord>, GitHubError> {
        let id = self.runner_group_id(org, group).await?;
        let path = format!("/orgs/{org}/actions/runner-groups/{id}/runners");
        let path = &path;
        let fetch =
            |page| self.get_chunk(path, PageQuery::query_for_page(page));
        Self::collect_runners(fetch).await
    }

    /// The runners registered to this repository.
    pub async fn repo_runners(&self) -> Result<Vec<RunnerRecord>, GitHubError> {
        let fetch = |page| async move {
            let owner = self.repo.owner.to_string();
            let runners = self
                .octo
                .actions()
                .list_repo_self_hosted_runners(
                    owner,
                    self.repo.name.to_string(),
                )
                .per_page(PageCollector::PER_PAGE)
                .page(page)
                .send()
                .await;
            runners.map(PageChunk::from).map_err(GitHubError::from)
        };
        Self::collect_runners(fetch).await
    }

    /// Every runner the pages `fetch` reads hold, each once.
    async fn collect_runners<Page>(
        fetch: impl FnMut(u32) -> Page,
    ) -> Result<Vec<RunnerRecord>, GitHubError>
    where
        Page: Future<Output = Result<PageChunk<SelfHostedRunner>, GitHubError>>,
    {
        let runners = PageCollector::collect_pages(
            PageGoal::All,
            fetch,
            |runner| runner.id,
            |_| true,
        )
        .await?;
        Ok(runners.into_iter().map(RunnerRecord::from).collect())
    }

    /// The id of runner group `group`, the organization's own over inherited.
    async fn runner_group_id(
        &self,
        org: &RepoOwner,
        group: &str,
    ) -> Result<RunnerGroupId, GitHubError> {
        let path = format!("/orgs/{org}/actions/runner-groups");
        let path = &path;
        let groups = PageCollector::collect_pages(
            PageGoal::All,
            |page| async move {
                let list: WireGroups = self
                    .octo
                    .get(path, Some(&PageQuery::query_for_page(page)))
                    .await?;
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
