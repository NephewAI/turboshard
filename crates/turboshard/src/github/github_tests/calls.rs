//! One run read, cancelled, refused and timed out, and what the client keeps
//! to itself.

use std::time::Duration;

use futures::future::BoxFuture;
use httpmock::Method;
use rstest::rstest;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_setups::{RepoZipball, ZipballSource};

use super::PATIENT;
use crate::github::{GitHubClient, GitHubError};
use crate::lib_tests::helpers::mock_github::{self, MockGithub};

/// What a call that takes a deadline gives back, whose answer does not matter.
type CallFuture = BoxFuture<'static, Result<(), GitHubError>>;

/// A call that takes a deadline.
type Call = fn(GitHubClient, Duration) -> CallFuture;

/// The run that the server knows.
const RUN: RunId = RunId(30_433_642);

#[tokio::test(flavor = "multi_thread")]
async fn a_run_is_read_with_our_headers() {
    let case = MockGithub::open_case();
    let path = case.repo_path("/actions/runs/30433642");
    case.add_route(Method::GET, &path, |when, then| {
        when.header("user-agent", "octocrab")
            .header("x-github-api-version", "2022-11-28");
        then.status(200).body(mock_github::WORKFLOW_RUN);
    })
    .await;
    let github = case.github_client(mock_github::TOKEN);
    let found = github.workflow_run(RUN, PATIENT).await.unwrap();
    assert_eq!((found.id, found.attempt), (RUN, RunAttempt(1)));
}

#[rstest]
#[case::running(202, "{}")]
#[case::finished_or_cancelled_by_a_retry(409, r#"{"message":"finished"}"#)]
#[tokio::test(flavor = "multi_thread")]
async fn a_run_is_cancelled_with_our_headers_even_when_it_is_cancelled(
    #[case] status: u16,
    #[case] body: &str,
) {
    let case = MockGithub::open_case();
    let path = case.repo_path("/actions/runs/30433642/cancel");
    case.add_route(Method::POST, &path, |when, then| {
        when.header("user-agent", "octocrab")
            .header("x-github-api-version", "2022-11-28");
        then.status(status).body(body);
    })
    .await;
    let github = case.github_client(mock_github::TOKEN);
    github.cancel_run(RUN, PATIENT).await.unwrap();
}

#[rstest]
#[case::read(
    Method::GET,
    "/actions/runs/1",
    |github: GitHubClient, deadline: Duration| -> CallFuture {
        Box::pin(async move {
            github.workflow_run(RunId(1), deadline).await.map(|_| ())
        })
    }
)]
#[case::cancel(
    Method::POST,
    "/actions/runs/1/cancel",
    |github: GitHubClient, deadline: Duration| -> CallFuture {
        Box::pin(async move { github.cancel_run(RunId(1), deadline).await })
    }
)]
#[case::zipball(
    Method::GET,
    "/zipball/abc",
    |github: GitHubClient, deadline: Duration| -> CallFuture {
        Box::pin(async move {
            let slug = github.repo.clone();
            let at = "abc".to_owned();
            let got = github.download_zipball(&slug, &at, deadline).await;
            got.map(|_| ())
        })
    }
)]
#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_outruns_its_deadline_is_timed_out(
    #[case] method: Method,
    #[case] tail: &str,
    #[case] call: Call,
) {
    let case = MockGithub::open_case();
    let stall = Duration::from_secs(2);
    let deadline = Duration::from_millis(100);
    let path = case.repo_path(tail);
    case.serve_slowly(method, &path, stall, mock_github::WORKFLOW_RUN)
        .await;
    let failed = call(case.github_client(mock_github::TOKEN), deadline).await;
    let late = GitHubError::TimedOut(deadline);
    assert_eq!(failed.unwrap_err().to_string(), late.to_string());
}

#[rstest]
#[case::bad_request(400, 1)]
#[case::not_found(404, 1)]
#[case::unprocessable(422, 1)]
#[case::just_below_too_many_requests(428, 1)]
#[case::too_many_requests(429, 4)]
#[case::just_above_too_many_requests(430, 1)]
#[case::last_client_error(499, 1)]
#[case::first_server_error(500, 4)]
#[case::bad_gateway(502, 4)]
#[case::last_server_error(599, 4)]
#[tokio::test(flavor = "multi_thread")]
async fn a_5xx_or_429_is_retried_three_times_and_every_other_4xx_never(
    #[case] status: u16,
    #[case] tries: usize,
) {
    let case = MockGithub::open_case();
    let path = case.repo_path("/actions/runs/7");
    let refused = case.serve_refusal(Method::GET, &path, status).await;
    let github = case.github_client(mock_github::TOKEN);
    let answer = github.workflow_run(RunId(7), PATIENT).await;
    assert_eq!(refused.calls_async().await, tries);
    let code = answer.unwrap_err().status_code().map(|code| code.as_u16());
    assert_eq!(code, Some(status));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_client_holding_a_token_prints_without_it() {
    let case = MockGithub::open_case();
    let shown = format!("{:?}", case.github_client("secret-0f3a-token"));
    assert!(shown.starts_with("GitHub { repo: "));
    assert!(shown.contains(&format!("{:?}", case.repo_slug())));
    assert!(!shown.contains("secret-0f3a-token"));
}

#[rstest]
#[case::empty(&[])]
#[case::text(b"PK\x03\x04 an archive")]
#[case::every_byte_value(&[0, 10, 13, 127, 128, 255])]
#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host(
    #[case] archive: &[u8],
) {
    let case = MockGithub::open_case();
    let bearer = format!("Bearer {}", mock_github::TOKEN);
    let port = MockGithub::mock_port();
    let target = case.other_path("/archive");
    let elsewhere = format!("http://localhost:{port}{target}");
    let redirect = case
        .add_route(
            Method::GET,
            &case.repo_path("/zipball/abc"),
            |when, then| {
                when.header("authorization", bearer);
                then.status(302).header("location", elsewhere);
            },
        )
        .await;
    let served = case
        .add_route(Method::GET, &target, |when, then| {
            when.header_missing("authorization");
            then.status(200).body(archive);
        })
        .await;
    let github = case.github_client(mock_github::TOKEN);
    let slug = case.repo_slug();
    let got = ZipballSource::fetch_zipball(&github, &slug, "abc");
    assert_eq!(got.await.ok(), Some(RepoZipball(archive.to_vec().into())));
    assert_eq!(redirect.calls_async().await, 1);
    assert_eq!(served.calls_async().await, 1);
}
