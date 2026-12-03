//! Why a remote action couldn't be had.

use super::repo_slug::RepoSlug;
use super::repo_zipball::DownloadError;

/// Why a remote action couldn't be had.
#[derive(Debug, thiserror::Error)]
pub enum FetchError {
    /// No API client was given.
    #[error("`{slug}@{at}` is a remote action, but `run` has no GitHub client")]
    NoClient {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
    },
    /// `RUNNER_TOOL_CACHE` is unset.
    #[error(
        "RUNNER_TOOL_CACHE isn't set, so there is nowhere to keep `{slug}@{at}`"
    )]
    NoToolCache {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
    },
    /// The download failed.
    #[error("couldn't download `{slug}@{at}`")]
    Download {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
        /// What the API said.
        #[source]
        error: DownloadError,
    },
    /// Unpacking failed.
    #[error("couldn't unpack `{slug}@{at}`: {reason}")]
    Unpack {
        /// The repository.
        slug: RepoSlug,
        /// The ref.
        at: String,
        /// Why.
        reason: String,
    },
}
