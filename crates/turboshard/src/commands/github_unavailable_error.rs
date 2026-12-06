//! The GitHub client of the run's repository.

use secrecy::SecretString;

use crate::actions::api::{
    ApiUrl, ApiUrlError, GitHubClient, GitHubError, RepoSlug, SlugError,
};
use crate::commands::MissingRunVariableError;
use crate::environment::ProcessEnvironment;

/// Why GitHub can't be asked at all.
#[derive(Debug, thiserror::Error)]
pub enum GitHubUnavailableError {
    /// A variable the runner sets is unset.
    #[error(transparent)]
    Unset(#[from] MissingRunVariableError),
    /// The repository isn't `owner/name`.
    #[error(transparent)]
    Slug(#[from] SlugError),
    /// The API address isn't a URL.
    #[error("GITHUB_API_URL isn't a safe URL")]
    Url(#[from] ApiUrlError),
    /// `GITHUB_WORKFLOW_REF` is unset or isn't in this repository.
    #[error("GITHUB_WORKFLOW_REF doesn't name a workflow of this repository")]
    NoWorkflow,
    /// The client didn't build.
    #[error(transparent)]
    Client(#[from] GitHubError),
}

impl TryFrom<&ProcessEnvironment> for GitHubClient {
    type Error = GitHubUnavailableError;

    /// A client of the run's repository, signed in with `github-token`.
    fn try_from(
        environment: &ProcessEnvironment,
    ) -> Result<Self, GitHubUnavailableError> {
        let run = &environment.run;
        let repository = run.repository.as_ref();
        let slug: RepoSlug = repository
            .ok_or(MissingRunVariableError("GITHUB_REPOSITORY"))?
            .as_str()
            .parse()?;
        let url = run
            .api_url
            .as_ref()
            .ok_or(MissingRunVariableError("GITHUB_API_URL"))?;
        let url: ApiUrl = url.as_str().parse()?;
        let token = environment
            .github_token()
            .unwrap_or_else(|| SecretString::from(String::new()));
        Ok(Self::new(&url, slug, token)?)
    }
}
