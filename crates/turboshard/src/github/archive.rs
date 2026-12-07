//! The download of a repository's zip archive, which remote actions are
//! unpacked from.

use std::time::Duration;

use futures::future::BoxFuture;
use http_body_util::BodyExt;
use octocrab::map_github_error;
use turboshard_setups::{DownloadError, ZipballSource};

use super::deadline::run_with_deadline;
use super::segment::PathSegment;
use super::{GitHubClient, GitHubError, RepoSlug, RepoZipball};

/// The deadline for downloading a remote action's archive, in seconds.
const DOWNLOAD: Duration = Duration::from_secs(120);

impl GitHubClient {
    /// # Download Repository Archive
    ///
    /// Downloads the zip archive of a repository at a commit or other ref.
    /// Fails with a timeout when the download takes longer than `deadline`.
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
