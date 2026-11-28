//! A 403 is a rate limit only when the quota is spent.

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;

use super::PATIENT;
use super::support::{self, Block, Case, Failure};
use crate::actions::api::{GitHubError, HttpStatus, RunId};

/// A 403 that names how much of the quota is left.
#[derive(Debug, TypeGenerator)]
struct Quota {
    /// The `x-ratelimit-remaining` it carries.
    remaining: u8,
}

impl Quota {
    /// Calls the server and checks only a spent quota is a rate limit.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open()?;
        let left = self.remaining.to_string();
        let path = case.repo("/actions/runs/7");
        let refused = case
            .route(Method::GET, &path, |_, then| {
                then.status(403).header("x-ratelimit-remaining", left);
            })
            .await;
        let github = case.github(support::TOKEN)?;
        let answer = github.workflow_run(RunId(7), PATIENT).await;
        let expected = match self.remaining {
            0 => GitHubError::RateLimited(None),
            _ => GitHubError::Status(HttpStatus(403)),
        };
        let failed = answer.err().map(|error| error.to_string());
        assert_eq!(failed, Some(expected.to_string()));
        assert_eq!(refused.calls_async().await, 1);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_403_is_a_rate_limit_only_when_the_quota_is_spent() {
    check!()
        .with_type::<Quota>()
        .for_each(|quota| Block::on(quota.check()));
}
