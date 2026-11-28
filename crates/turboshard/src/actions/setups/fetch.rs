//! Remote actions: downloaded at their commit into the tool cache, once.

mod error;
mod unpack;

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::actions::api::{
    Deadline, GitHub, GitRef, Owner, RepoName, RepoSlug, Zipball,
};
use crate::environment::Reason;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use unpack::{Limits, Staging};

pub use error::FetchError;

#[cfg(test)]
mod tests;

/// How long a remote action's archive may take to download.
const DOWNLOAD: Deadline = Deadline(Duration::from_secs(120));

/// Where a remote action lives and how to get it.
#[derive(Debug)]
pub(crate) struct Remote<'a> {
    /// The repository.
    pub(crate) slug: RepoSlug,
    /// The commit, tag or branch.
    pub(crate) at: GitRef,
    /// The client, if the run has one.
    pub(crate) github: Option<&'a GitHub>,
    /// The tool cache, if the runner has one.
    pub(crate) tool_cache: Option<&'a Path>,
}

impl Remote<'_> {
    /// The directory for `owner/repo` at a ref under the tool cache.
    pub(crate) fn cache_dir(
        cache: &Path,
        owner: &Owner,
        repo: &RepoName,
        at: &GitRef,
    ) -> PathBuf {
        let at = utf8_percent_encode(&at.0, NON_ALPHANUMERIC).to_string();
        cache
            .join("turboshard-actions")
            .join(owner.to_string())
            .join(repo.to_string())
            .join(at)
    }

    /// The downloaded repository's root, downloading it when it isn't there.
    pub(crate) async fn ensure(&self) -> Result<PathBuf, FetchError> {
        let cache = self.tool_cache.ok_or_else(|| FetchError::NoToolCache {
            slug: self.slug.clone(),
            at: self.at.clone(),
        })?;
        let dir =
            Self::cache_dir(cache, &self.slug.owner, &self.slug.name, &self.at);
        if tokio::fs::try_exists(&dir).await.unwrap_or(false) {
            return Ok(dir);
        }
        let zip = self.download().await?;
        let target = dir.clone();
        tokio::task::spawn_blocking(move || Self::unpack(&zip, &target))
            .await
            .map_err(io::Error::other)
            .and_then(|unpacked| unpacked)
            .map_err(|error| FetchError::Unpack {
                slug: self.slug.clone(),
                at: self.at.clone(),
                reason: Reason::from(error.to_string()),
            })?;
        Ok(dir)
    }

    /// The repository's archive at the ref.
    async fn download(&self) -> Result<Zipball, FetchError> {
        let github = self.github.ok_or_else(|| FetchError::NoClient {
            slug: self.slug.clone(),
            at: self.at.clone(),
        })?;
        let zip = github.zipball(&self.slug, &self.at, DOWNLOAD).await;
        zip.map_err(|error| FetchError::Download {
            slug: self.slug.clone(),
            at: self.at.clone(),
            error: Box::new(error),
        })
    }

    /// Unpacks a zipball into `dir`, dropping its one top directory.
    pub(crate) fn unpack(zip: &Zipball, dir: &Path) -> io::Result<()> {
        Self::unpack_within(zip, dir, Limits::ARCHIVE)
    }

    /// Unpacks a zipball into `dir` if it stays within `limits`.
    fn unpack_within(
        zip: &Zipball,
        dir: &Path,
        limits: Limits,
    ) -> io::Result<()> {
        let staging = Staging::beside(dir)?;
        staging.extract(zip, limits)?;
        staging.publish(dir)
    }
}
