//! Remote actions: downloaded at their commit into the tool cache, once.

mod fetch_error;
mod repo_slug;
mod repo_zipball;
mod unpack_staging;

use std::io;
use std::path::{Path, PathBuf};

use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use unpack_staging::UnpackStaging;

pub use fetch_error::FetchError;
pub use repo_slug::{NameError, RepoName, RepoOwner, RepoSlug, SlugError};
pub use repo_zipball::{DownloadError, RepoZipball, ZipballSource};

#[cfg(test)]
mod tests;

/// Where a remote action lives and how to get it.
#[derive(Debug)]
pub(crate) struct RemoteAction<'a> {
    /// The repository.
    pub(crate) slug: RepoSlug,
    /// The commit, tag or branch.
    pub(crate) at: String,
    /// Where archives come from, if the run has a source.
    pub(crate) zipballs: Option<&'a dyn ZipballSource>,
    /// The tool cache, if the runner has one.
    pub(crate) tool_cache: Option<&'a Path>,
}

impl RemoteAction<'_> {
    /// The directory for `owner/repo` at a ref under the tool cache.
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

    /// The downloaded repository's root, downloading it when it isn't there.
    pub(crate) async fn ensure_checkout(&self) -> Result<PathBuf, FetchError> {
        let cache = self.tool_cache.ok_or_else(|| FetchError::NoToolCache {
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
        .map_err(|error| FetchError::Unpack {
            slug: self.slug.clone(),
            at: self.at.clone(),
            reason: error.to_string(),
        })?;
        Ok(dir)
    }

    /// The repository's archive at the ref.
    async fn download_zipball(&self) -> Result<RepoZipball, FetchError> {
        let source = self.zipballs.ok_or_else(|| FetchError::NoClient {
            slug: self.slug.clone(),
            at: self.at.clone(),
        })?;
        let zip = source.fetch_zipball(&self.slug, &self.at).await;
        zip.map_err(|error| FetchError::Download {
            slug: self.slug.clone(),
            at: self.at.clone(),
            error,
        })
    }

    /// Unpacks a zipball into `dir`, dropping its one top directory.
    pub(crate) fn unpack_zipball(
        zip: &RepoZipball,
        dir: &Path,
    ) -> io::Result<()> {
        let staging = UnpackStaging::stage_beside(dir)?;
        staging.extract_zipball(zip)?;
        staging.publish_staged(dir)
    }
}
