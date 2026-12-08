//! Which refusals the client retries.

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;

use super::PATIENT;
use super::helpers::mock_github::{self, ApiCase, Failure, block_on_case};
use turboshard_plan::RunId;

/// A refusal that the mock GitHub answers with on every try.
#[derive(Debug, TypeGenerator)]
struct RefusalCase {
    /// Holds any client or server error status.
    #[generator(400..=599)]
    status: u16,
}

impl RefusalCase {
    /// Tells whether the client tries again, which it does for a 429 and for
    /// the 5xx statuses.
    fn is_retried(&self) -> bool {
        matches!(self.status, 429 | 500..=599)
    }

    /// Calls the refusing server and checks the number of tries and the error.
    async fn check_refusal_retries(&self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let path = case.repo_path("/actions/runs/7");
        let refused = case.serve_refusal(Method::GET, &path, self.status).await;
        let github = case.github_client(mock_github::TOKEN)?;
        let answer = github.workflow_run(RunId(7), PATIENT).await;
        let tries = if self.is_retried() { 4 } else { 1 };
        assert_eq!(refused.calls_async().await, tries);
        let status = answer.err().and_then(|error| error.status_code());
        assert_eq!(status.map(|status| status.as_u16()), Some(self.status));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_5xx_or_429_is_retried_three_times_and_every_other_4xx_never() {
    check!()
        .with_type::<RefusalCase>()
        .for_each(|refusal| block_on_case(refusal.check_refusal_retries()));
}
