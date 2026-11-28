//! A repository's archive.

use http::Method;

use super::limit::Limit;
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
        let (owner, name) =
            (Segment(repo.owner.as_ref()), Segment(repo.name.as_ref()));
        let path = format!("/repos/{owner}/{name}/zipball/{}", Segment(&at.0));
        let bytes = deadline
            .run(self.fetch(Method::GET, &path, Limit::Zipball))
            .await?;
        Ok(Zipball(bytes))
    }
}
