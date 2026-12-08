//! This module downloads remote actions at their commit into the tool cache,
//! once, and re-exports the types that name them.

mod slug;
mod unpack;
mod zipball;

use std::io;
use std::path::{Path, PathBuf};

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use unpack::UnpackStaging;

use crate::SetupError;

pub use slug::{NameError, RepoName, RepoOwner, RepoSlug, SlugError};
pub use zipball::{DownloadError, RepoZipball, ZipballSource};

#[cfg(test)]
mod fetch_tests;

/// Where a remote action lives and how to get it.
#[derive(Debug)]
pub(crate) struct RemoteAction<'a> {
    /// The repository that holds the action.
    pub(crate) slug: RepoSlug,
    /// The commit, tag or branch of the action.
    pub(crate) at: String,
    /// Where archives come from, or `None` when the run has no source.
    pub(crate) zipballs: Option<&'a dyn ZipballSource>,
    /// The directory of the runner's tool cache, or `None` when the runner has
    /// none.
    pub(crate) tool_cache: Option<&'a Path>,
}

impl RemoteAction<'_> {
    /// Returns the directory for `owner/repo` at a ref under the tool cache.
    pub(crate) fn cache_dir(
        cache: &Path,
        owner: &RepoOwner,
        repo: &RepoName,
        at: &str,
    ) -> PathBuf {
        let at = utf8_percent_encode(at, NON_ALPHANUMERIC).to_string();
        cache
            .join("turboshard-actions")
            .join(owner.to_string())
            .join(repo.to_string())
            .join(at)
    }

    /// Returns the root of the downloaded repository, downloading and unpacking
    /// it when it is not in the cache.
    pub(crate) async fn ensure_checkout(&self) -> Result<PathBuf, SetupError> {
        let cache = self.tool_cache.ok_or_else(|| SetupError::NoToolCache {
            slug: self.slug.clone(),
            at: self.at.clone(),
        })?;
        let dir =
            Self::cache_dir(cache, &self.slug.owner, &self.slug.name, &self.at);
        if tokio::fs::try_exists(&dir).await.unwrap_or(false) {
            return Ok(dir);
        }
        let zip = self.download_zipball().await?;
        let target = dir.clone();
        tokio::task::spawn_blocking(move || {
            Self::unpack_zipball(&zip, &target)
        })
        .await
        .map_err(io::Error::other)
        .and_then(|unpacked| unpacked)
        .map_err(|error| SetupError::Unpack {
            slug: self.slug.clone(),
            at: self.at.clone(),
            reason: error.to_string(),
        })?;
        Ok(dir)
    }

    /// Downloads the archive of the repository at the ref.
    async fn download_zipball(&self) -> Result<RepoZipball, SetupError> {
        let source = self.zipballs.ok_or_else(|| SetupError::NoClient {
            slug: self.slug.clone(),
            at: self.at.clone(),
        })?;
        let zip = source.fetch_zipball(&self.slug, &self.at).await;
        zip.map_err(|error| SetupError::Download {
            slug: self.slug.clone(),
            at: self.at.clone(),
            error,
        })
    }

    /// Unpacks a zipball into `dir`, dropping the archive's one top directory.
    pub(crate) fn unpack_zipball(
        zip: &RepoZipball,
        dir: &Path,
    ) -> io::Result<()> {
        let staging = UnpackStaging::stage_beside(dir)?;
        staging.extract_zipball(zip)?;
        staging.publish_staged(dir)
    }
}
