//! A repository's archive.

use http_body_util::BodyExt;
use octocrab::map_github_error;

use super::segment::Segment;
use super::{Deadline, GitHub, GitHubError, GitRef, RepoSlug, Zipball};

impl GitHub {
    /// A repository's archive at a commit or other ref.
    pub async fn zipball(
        &self,
        repo: &RepoSlug,
        at: &GitRef,
        deadline: Deadline,
    ) -> Result<Zipball, GitHubError> {
        let path = format!("/repos/{repo}/zipball/{}", Segment(&at.0));
        let fetch = async {
            let response =
                map_github_error(self.octo._get(path).await?).await?;
            Ok(response.into_body().collect().await?.to_bytes())
        };
        deadline.run(fetch).await.map(Zipball)
    }
}
