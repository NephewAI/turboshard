//! Why a remote action couldn't be had.

use crate::actions::api::{GitHubError, GitRef, RepoSlug};
use crate::environment::Reason;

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
