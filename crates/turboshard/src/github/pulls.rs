//! The call that reads a pull request.

use super::wire::WirePull;
use super::{GitHubClient, GitHubError, PullNumber};

impl GitHubClient {
    /// # Read Head Branch
    ///
    /// Reads the name of the branch that a pull request of this repository
    /// wants to merge.
    pub async fn read_head_branch(
        &self,
        pull: PullNumber,
    ) -> Result<String, GitHubError> {
        let path = format!("/repos/{}/pulls/{}", self.repo, pull.0);
        let found: WirePull = self.octo.get(path, None::<&()>).await?;
        Ok(found.head.branch)
    }
}
