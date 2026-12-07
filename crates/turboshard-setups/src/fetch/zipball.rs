//! This module holds the archive of a repository and the trait of the sources
//! that download it.

use std::fmt::Debug;

use bytes::Bytes;
use futures::future::BoxFuture;

use super::slug::RepoSlug;

/// # Repository Zipball
///
/// The archive of a repository at a commit, as the bytes of a zip file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoZipball(pub Bytes);

/// # Download Error
///
/// Why a download failed, as the source reports it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct DownloadError(pub String);

/// # Zipball Source
///
/// A source that downloads the archive of a repository. The GitHub client
/// implements it.
pub trait ZipballSource: Debug + Send + Sync {
    /// # Zipball Fetch
    ///
    /// Downloads the archive of `repo` at `at`, which is a commit or another
    /// ref.
    fn fetch_zipball<'a>(
        &'a self,
        repo: &'a RepoSlug,
        at: &'a str,
    ) -> BoxFuture<'a, Result<RepoZipball, DownloadError>>;
}
