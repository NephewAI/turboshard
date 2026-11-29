//! A repository's archive.

use std::time::Duration;

use futures::future::BoxFuture;
use http_body_util::BodyExt;
use octocrab::map_github_error;
use turboshard_setups::{DownloadError, ZipballSource};

use super::segment::Segment;
use super::{Deadline, GitHub, GitHubError, RepoSlug, RepoZipball};

/// How long a remote action's archive may take to download.
const DOWNLOAD: Deadline = Deadline(Duration::from_secs(120));

impl GitHub {
    /// A repository's archive at a commit or other ref.
    pub async fn zipball(
        &self,
        repo: &RepoSlug,
        at: &str,
        deadline: Deadline,
    ) -> Result<RepoZipball, GitHubError> {
        let path = format!("/repos/{repo}/zipball/{}", Segment(at));
        let fetch = async {
            let response =
                map_github_error(self.octo._get(path).await?).await?;
            Ok(response.into_body().collect().await?.to_bytes())
        };
        deadline.run(fetch).await.map(RepoZipball)
    }
}

impl ZipballSource for GitHub {
    fn fetch_zipball<'a>(
        &'a self,
        repo: &'a RepoSlug,
        at: &'a str,
    ) -> BoxFuture<'a, Result<RepoZipball, DownloadError>> {
        Box::pin(async move {
            let zipball = self.zipball(repo, at, DOWNLOAD).await;
            zipball.map_err(|error| DownloadError(error.to_string()))
        })
    }
}
