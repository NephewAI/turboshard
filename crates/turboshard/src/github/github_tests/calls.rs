//! One run read, cancelled and timed out.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;
use turboshard_plan::{RunAttempt, RunId};

use super::PATIENT;
use super::helpers::mock_github::{self, ApiCase, Failure, block_on_case};
use crate::github::GitHubError;

/// A call about one workflow run.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum SingleCall {
    /// Reads the run.
    Read,
    /// Cancels a run that is still going.
    Cancel,
    /// Cancels a run that has finished, or that a retry already cancelled.
    CancelFinished,
}

impl SingleCall {
    /// Returns the run that the server knows.
    const RUN: RunId = RunId(30_433_642);

    /// Serves the run and its cancellation to requests that carry the expected
    /// headers.
    async fn serve_run_and_cancel(self, case: &ApiCase) {
        let (status, body) = match self {
            Self::CancelFinished => (409, r#"{"message":"finished"}"#),
            Self::Read | Self::Cancel => (202, "{}"),
        };
        let agent = "octocrab";
        let base = case.repo_path("/actions/runs/30433642");
        let cancel = format!("{base}/cancel");
        case.add_route(Method::GET, &base, |when, then| {
            when.header("user-agent", agent)
                .header("x-github-api-version", "2022-11-28");
            then.status(200).body(mock_github::WORKFLOW_RUN);
        })
        .await;
        case.add_route(Method::POST, &cancel, |when, then| {
            when.header("user-agent", agent)
                .header("x-github-api-version", "2022-11-28");
            then.status(status).body(body);
        })
        .await;
    }

    /// Makes the call against a server that answers as GitHub's examples do.
    async fn check_single_call(self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let github = case.github_client(mock_github::TOKEN)?;
        let run = Self::RUN;
        self.serve_run_and_cancel(&case).await;
        match self {
            Self::Read => {
                let found = github.workflow_run(run, PATIENT).await?;
                assert_eq!((found.id, found.attempt), (run, RunAttempt(1)));
            }
            Self::Cancel | Self::CancelFinished => {
                github.cancel_run(run, PATIENT).await?;
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_is_read_and_cancelled_with_our_headers_even_when_cancelled() {
    check!()
        .with_type::<SingleCall>()
        .for_each(|call| block_on_case(call.check_single_call()));
}

/// A call that takes a deadline.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum ApiCall {
    /// Reads a run.
    Read,
    /// Cancels a run.
    Cancel,
    /// Downloads a repository archive.
    RepoZipball,
}

impl ApiCall {
    /// Calls a server that stalls, with a deadline that the stall outruns.
    async fn check_timed_out_call(self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let stall = Duration::from_secs(2);
        let deadline = Duration::from_millis(100);
        let (method, path) = match self {
            Self::Read => (Method::GET, case.repo_path("/actions/runs/1")),
            Self::Cancel => {
                (Method::POST, case.repo_path("/actions/runs/1/cancel"))
            }
            Self::RepoZipball => (Method::GET, case.repo_path("/zipball/abc")),
        };
        case.serve_slowly(method, &path, stall, mock_github::WORKFLOW_RUN)
            .await;
        let github = case.github_client(mock_github::TOKEN)?;
        let at = "abc".to_owned();
        let failed = match self {
            Self::Read => github.workflow_run(RunId(1), deadline).await.err(),
            Self::Cancel => github.cancel_run(RunId(1), deadline).await.err(),
            Self::RepoZipball => github
                .download_zipball(&case.repo_slug(), &at, deadline)
                .await
                .err(),
        };
        let late = GitHubError::TimedOut(deadline);
        let failed = failed.map(|error| error.to_string());
        assert_eq!(failed, Some(late.to_string()));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_outruns_its_deadline_is_timed_out() {
    check!()
        .with_type::<ApiCall>()
        .exhaustive()
        .for_each(|call| block_on_case(call.check_timed_out_call()));
}
