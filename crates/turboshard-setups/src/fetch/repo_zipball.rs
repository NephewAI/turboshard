//! A repository's archive, and what downloads it.

use std::fmt::Debug;

use bytes::Bytes;
use futures::future::BoxFuture;

use super::repo_slug::RepoSlug;

/// A repository's archive at a commit, as a zip file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoZipball(pub Bytes);

/// Why a download failed, as the source tells it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct DownloadError(pub String);

/// Downloads a repository's archive; the GitHub client implements it.
pub trait ZipballSource: Debug + Send + Sync {
    /// The archive of `repo` at `at`, a commit or other ref.
    fn fetch_zipball<'a>(
        &'a self,
        repo: &'a RepoSlug,
        at: &'a str,
    ) -> BoxFuture<'a, Result<RepoZipball, DownloadError>>;
}
