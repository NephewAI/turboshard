//! The GitHub client and the run's keys, built from the environment.

use crate::actions::api::{ApiUrl, GitHub, RepoSlug, Token};
use crate::actions::protocol::Message;
use crate::environment::{Environment, RunContext};
use crate::turbo::cache::RunKey;

use super::RunError;

/// What the environment says about GitHub.
#[derive(Debug, Clone, Copy)]
pub struct Connection<'a>(pub &'a Environment);

impl Connection<'_> {
    /// A client with the `github-token` input; none off GitHub or without it.
    pub fn client(&self) -> Result<Option<GitHub>, RunError> {
        let run = &self.0.run;
        let (Some(url), Some(repository), Some(token)) = (
            run.api_url.as_ref(),
            run.repository.as_ref(),
            self.0.github_token(),
        ) else {
            return Ok(None);
        };
        let url: ApiUrl = url.as_ref().parse().map_err(RunError::ApiUrl)?;
        let slug: RepoSlug = repository.as_ref().parse()?;
        let token = Token(token.as_ref().to_owned());
        Ok(Some(GitHub::new(&url, slug, token)?))
    }

    /// This attempt's key in the remote cache.
    pub fn key(&self) -> Result<RunKey, RunError> {
        Self::key_of(&self.0.run)
    }

    /// The key of a run, when the runner set its parts.
    fn key_of(run: &RunContext) -> Result<RunKey, RunError> {
        let missing = |name: &str| RunError::Missing {
            name: Message::from(name),
        };
        Ok(RunKey {
            repository: run
                .repository
                .clone()
                .ok_or_else(|| missing("GITHUB_REPOSITORY"))?,
            run: run.run_id.ok_or_else(|| missing("GITHUB_RUN_ID"))?,
            attempt: run
                .run_attempt
                .ok_or_else(|| missing("GITHUB_RUN_ATTEMPT"))?,
        })
    }
}
