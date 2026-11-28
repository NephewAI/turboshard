//! Why GitHub can't be asked.

use crate::actions::api::{ApiUrlError, GitHubError, SlugError};

/// Why GitHub can't be asked at all.
#[derive(Debug, thiserror::Error)]
pub(in crate::commands::plan) enum Unavailable {
    /// `GITHUB_REPOSITORY` is unset.
    #[error("GITHUB_REPOSITORY is unset")]
    NoRepository,
    /// `GITHUB_API_URL` is unset.
    #[error("GITHUB_API_URL is unset")]
    NoApiUrl,
    /// `GITHUB_WORKFLOW_REF` is unset or isn't in this repository.
    #[error("GITHUB_WORKFLOW_REF doesn't name a workflow of this repository")]
    NoWorkflow,
    /// The repository isn't `owner/name`.
    #[error(transparent)]
    Slug(#[from] SlugError),
    /// The API address isn't a URL.
    #[error("GITHUB_API_URL isn't a safe URL: {0}")]
    Url(#[from] ApiUrlError),
    /// The client didn't build.
    #[error(transparent)]
    Client(#[from] GitHubError),
}
