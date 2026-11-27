//! Remote actions: downloaded at their commit into the tool cache, once.

use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::actions::api::{
    Deadline, GitHub, GitHubError, GitRef, Owner, RepoName, RepoSlug, Zipball,
};
use crate::environment::Reason;

/// How long a remote action's archive may take to download.
const DOWNLOAD: Deadline = Deadline(Duration::from_secs(120));

/// Why a remote action couldn't be had.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    /// No API client was given.
    #[error(
        "`{slug}@{at}` is a remote action, but `run` has no GitHub client to download it"
    )]
    NoClient {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: GitRef,
    },
    /// `RUNNER_TOOL_CACHE` is unset.
    #[error(
        "RUNNER_TOOL_CACHE isn't set, so there is nowhere to keep `{slug}@{at}`"
    )]
    NoToolCache {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: GitRef,
    },
    /// The download failed.
    #[error("couldn't download `{slug}@{at}`")]
    Download {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: GitRef,
        /// What the API said.
        #[source]
        error: Box<GitHubError>,
    },
    /// Unpacking failed.
    #[error("couldn't unpack `{slug}@{at}`: {reason}")]
    Unpack {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: GitRef,
        /// Why.
        reason: Reason,
    },
}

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
        let at = at.0.replace(['/', '\\'], "_");
        cache
            .join("turboshard-actions")
            .join(&owner.0)
            .join(&repo.0)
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
        let staging =
            dir.with_extension(format!("partial-{}", std::process::id()));
        std::fs::remove_dir_all(&staging).ok();
        let mut archive = zip::ZipArchive::new(io::Cursor::new(zip.0.clone()))
            .map_err(io::Error::other)?;
        for index in 0..archive.len() {
            let mut entry =
                archive.by_index(index).map_err(io::Error::other)?;
            let Some(name) = entry.enclosed_name() else {
                continue;
            };
            let relative: PathBuf = name.components().skip(1).collect();
            if relative.as_os_str().is_empty() {
                continue;
            }
            Self::write_entry(&mut entry, &staging.join(relative))?;
        }
        std::fs::create_dir_all(&staging)?;
        match std::fs::rename(&staging, dir) {
            Ok(()) => Ok(()),
            Err(_) if dir.is_dir() => std::fs::remove_dir_all(&staging),
            Err(error) => Err(error),
        }
    }

    /// Writes one archive entry to `target`, keeping the executable bit.
    fn write_entry(
        entry: &mut zip::read::ZipFile<'_, impl Read>,
        target: &Path,
    ) -> io::Result<()> {
        if entry.is_dir() {
            return std::fs::create_dir_all(target);
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::File::create(target)?;
        io::copy(entry, &mut file)?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(mode))?;
        }
        Ok(())
    }
}
