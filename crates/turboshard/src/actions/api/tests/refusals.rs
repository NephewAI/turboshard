//! Which refusals the client retries, and for how long.

use std::net::TcpListener;
use std::time::{Duration, Instant};

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;

use super::PATIENT;
use super::support::{self, Block, Case, Failure};
use crate::actions::api::{
    ApiUrl, BackoffStart, GitHub, GitHubError, HttpStatus, RetryAfter, RunId,
    Token,
};

/// A refusal GitHub answers every try with.
#[derive(Debug, TypeGenerator)]
struct Refusal {
    /// Any client or server error status.
    #[generator(400..=599)]
    status: u16,
}

impl Refusal {
    /// Whether the client tries again, which is the transient statuses.
    fn retried(&self) -> bool {
        matches!(self.status, 408 | 429 | 500..=599)
    }

    /// Calls the refusing server and checks tries and error.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open()?;
        let path = case.repo("/actions/runs/7");
        let refused = case.refuse(Method::GET, &path, self.status).await;
        let github = case.github(support::TOKEN)?;
        let answer = github.workflow_run(RunId(7), PATIENT).await;
        assert_eq!(
            refused.calls_async().await,
            if self.retried() { 3 } else { 1 }
        );
        let expected = match self.status {
            429 => format!("{:?}", GitHubError::RateLimited(None)),
            status => format!("{:?}", GitHubError::Status(HttpStatus(status))),
        };
        assert_eq!(format!("{:?}", answer.err()), format!("Some({expected})"));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_5xx_408_or_429_is_retried_twice_and_every_other_4xx_never() {
    check!()
        .with_type::<Refusal>()
        .for_each(|refusal| Block::on(refusal.check()));
}

/// Which refusal GitHub gives a client that is going too fast.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Pace {
    /// A secondary rate limit.
    Forbidden,
    /// A primary rate limit.
    TooMany,
}

/// A rate limit, and the wait it names.
#[derive(Debug, TypeGenerator)]
struct Slowdown {
    /// Which refusal it is.
    limit: Pace,
    /// The seconds in `Retry-After`.
    seconds: u16,
}

impl Slowdown {
    /// Calls the limiting server, retrying only when the wait fits the backoff.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open()?;
        let status = match self.limit {
            Pace::Forbidden => 403,
            Pace::TooMany => 429,
        };
        let seconds = self.seconds.to_string();
        let path = case.repo("/actions/runs/7");
        let limited = case
            .route(Method::GET, &path, |_, then| {
                then.status(status).header("retry-after", seconds);
            })
            .await;
        let github = case.github(support::TOKEN)?;
        let answer = github.workflow_run(RunId(7), PATIENT).await;
        let wait = Duration::from_secs(u64::from(self.seconds));
        let limit = GitHubError::RateLimited(Some(RetryAfter(wait)));
        let failed = answer.err().map(|error| error.to_string());
        assert_eq!(failed, Some(limit.to_string()));
        let tries = if self.seconds == 0 { 3 } else { 1 };
        assert_eq!(limited.calls_async().await, tries);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wait_beyond_the_next_backoff_step_is_not_retried() {
    check!()
        .with_type::<Slowdown>()
        .for_each(|slowdown| Block::on(slowdown.check()));
}

/// How long a refused connection may take to fail, well under one backoff.
const PROMPT: Duration = Duration::from_millis(500);

/// A port nothing listens on.
fn dead_address() -> Result<String, String> {
    let listener =
        TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    Ok(format!("http://127.0.0.1:{port}"))
}

/// A connection nobody accepts fails at once instead of waiting out retries.
async fn refused_connection() -> Result<(), Failure> {
    let url = dead_address()
        .map_err(Failure::Setup)?
        .parse::<ApiUrl>()
        .map_err(|error| Failure::Setup(error.to_string()))?;
    let github = GitHub::with_backoff(
        &url,
        Case::open()?.slug(),
        Token(support::TOKEN.to_owned()),
        BackoffStart(Duration::from_secs(1)),
    )
    .map_err(|error| Failure::Setup(error.to_string()))?;
    let started = Instant::now();
    let answer = github.workflow_run(RunId(7), PATIENT).await;
    assert!(matches!(answer, Err(GitHubError::Client(_))), "{answer:?}");
    assert!(started.elapsed() < PROMPT, "{:?}", started.elapsed());
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_connection_fails_at_once_without_a_retry() {
    check!()
        .with_type::<()>()
        .exhaustive()
        .for_each(|()| Block::on(refused_connection()));
}
