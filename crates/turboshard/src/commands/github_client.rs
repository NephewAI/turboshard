//! The conversion that builds the GitHub API client from the runner's
//! environment.

use eyre::WrapErr as _;
use secrecy::SecretString;

use crate::environment::ProcessEnvironment;
use crate::github::GitHubClient;
use turboshard_setups::RepoSlug;

impl TryFrom<&ProcessEnvironment> for GitHubClient {
    type Error = eyre::Report;

    /// Builds a client for `GITHUB_REPOSITORY` at `GITHUB_API_URL`, signed in
    /// with the `github-token` input. The token is empty when the input is
    /// unset.
    fn try_from(environment: &ProcessEnvironment) -> eyre::Result<Self> {
        let run = &environment.guaranteed;
        let slug: RepoSlug = run
            .repository
            .parse()
            .wrap_err("GITHUB_REPOSITORY isn't `owner/name`")?;
        let token = environment
            .github_token()
            .unwrap_or_else(|| SecretString::from(String::new()));
        Self::new(&run.api_url, slug, token)
            .wrap_err("couldn't build the GitHub client")
    }
}
