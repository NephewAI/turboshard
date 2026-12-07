//! The GitHub client of the run's repository.

use eyre::WrapErr as _;
use secrecy::SecretString;

use crate::commands::MissingRunVariableError;
use crate::environment::ProcessEnvironment;
use crate::github::{ApiUrl, GitHubClient};
use turboshard_setups::RepoSlug;

impl TryFrom<&ProcessEnvironment> for GitHubClient {
    type Error = eyre::Report;

    /// A client of the run's repository, signed in with `github-token`.
    fn try_from(environment: &ProcessEnvironment) -> eyre::Result<Self> {
        let run = &environment.run;
        let repository = run.repository.as_ref();
        let slug: RepoSlug = repository
            .ok_or(MissingRunVariableError("GITHUB_REPOSITORY"))?
            .as_str()
            .parse()
            .wrap_err("GITHUB_REPOSITORY isn't `owner/name`")?;
        let url = run
            .api_url
            .as_ref()
            .ok_or(MissingRunVariableError("GITHUB_API_URL"))?;
        let url: ApiUrl = url
            .as_str()
            .parse()
            .wrap_err("GITHUB_API_URL isn't a safe URL")?;
        let token = environment
            .github_token()
            .unwrap_or_else(|| SecretString::from(String::new()));
        Self::new(&url, slug, token)
            .wrap_err("couldn't build the GitHub client")
    }
}
