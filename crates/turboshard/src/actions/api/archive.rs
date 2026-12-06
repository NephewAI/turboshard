//! A repository's archive.

use std::time::Duration;

use futures::future::BoxFuture;
use http_body_util::BodyExt;
use octocrab::map_github_error;
use turboshard_setups::{DownloadError, ZipballSource};

use super::deadline::run_with_deadline;
use super::segment::PathSegment;
use super::{GitHubClient, GitHubError, RepoSlug, RepoZipball};

/// How long a remote action's archive may take to download.
const DOWNLOAD: Duration = Duration::from_secs(120);

impl GitHubClient {
    /// A repository's archive at a commit or other ref.
    pub async fn download_zipball(
        &self,
        repo: &RepoSlug,
        at: &str,
        deadline: Duration,
    ) -> Result<RepoZipball, GitHubError> {
        let path = format!("/repos/{repo}/zipball/{}", PathSegment(at));
        let fetch = async {
            let response =
                map_github_error(self.octo._get(path).await?).await?;
            Ok(response.into_body().collect().await?.to_bytes())
        };
        run_with_deadline(deadline, fetch).await.map(RepoZipball)
    }
}

impl ZipballSource for GitHubClient {
    fn fetch_zipball<'a>(
        &'a self,
        repo: &'a RepoSlug,
        at: &'a str,
    ) -> BoxFuture<'a, Result<RepoZipball, DownloadError>> {
        Box::pin(async move {
            let zipball = self.download_zipball(repo, at, DOWNLOAD).await;
            zipball.map_err(|error| DownloadError(error.to_string()))
        })
    }
}
