//! Paging, retries, redirects and GitHub's own examples, against a mock.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use httpmock::Method;
use octocrab::models::actions::SelfHostedRunner;
use octocrab::models::workflows::Run;

pub(super) mod support;

use support::{Block, Case, Example, Failure};

use super::wire::Group;
use super::{
    GitHubError, GitRef, HttpStatus, Owner, RepoName, RepoSlug, RetryAfter,
    RunAttempt, RunId, RunQuery, RunnerGroupName, WorkflowPath, Zipball,
};

/// A list of runners, and how many the server shows a page.
#[derive(Debug, TypeGenerator)]
struct Paging {
    /// How many runners one page holds.
    #[generator(1..=100)]
    size: u8,
    /// How many full pages the list fills, 10 being the most read.
    #[generator(0..=10)]
    full: u8,
    /// How many runners spill onto one more page.
    spill: u8,
}

impl Paging {
    /// How many runners the list holds.
    fn total(&self) -> usize {
        let size = usize::from(self.size);
        let spill = usize::from(self.spill.min(self.size.saturating_sub(1)));
        match self.full {
            10 => size.saturating_mul(10),
            full => {
                size.saturating_mul(usize::from(full)).saturating_add(spill)
            }
        }
    }

    /// The pages the server serves, each under its page number.
    async fn serve(&self, case: &Case) {
        let (size, total) = (usize::from(self.size), self.total());
        for page in 1..=total.div_ceil(size).max(1) {
            let first = page.saturating_sub(1).saturating_mul(size);
            let last = first.saturating_add(size).min(total);
            let runners: Vec<_> = (first..last).map(Self::runner).collect();
            let body = Example::list("runners", &runners, total);
            case.route(
                Method::GET,
                "/repos/o/r/actions/runners",
                |when, then| {
                    when.query_param("per_page", "100")
                        .query_param("page", page.to_string());
                    then.status(200).body(body);
                },
            )
            .await;
        }
    }

    /// The example runner numbered `number`.
    fn runner(number: usize) -> serde_json::Value {
        Example::runner(number, &format!("runner-{number}"))
    }

    /// Reads the list and checks every runner came once, in order.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
        self.serve(&case).await;
        let runners = case.github(support::TOKEN)?.repo_runners().await?;
        let names: Vec<_> =
            runners.into_iter().map(|runner| runner.name.0).collect();
        let expected: Vec<_> = (0..self.total())
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn paging_returns_every_runner_once_at_any_page_size() {
    check!()
        .with_type::<Paging>()
        .for_each(|paging| Block::on(paging.check()));
}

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
        let case = Case::open();
        let path = "/repos/o/r/actions/runs/7";
        let refused = case.refuse(Method::GET, path, self.status).await;
        let github = case.github(support::TOKEN)?;
        let answer = github.workflow_run(RunId(7)).await;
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
enum Limit {
    /// A secondary rate limit.
    Forbidden,
    /// A primary rate limit.
    TooMany,
}

/// A rate limit, and the wait it names.
#[derive(Debug, TypeGenerator)]
struct Slowdown {
    /// Which refusal it is.
    limit: Limit,
    /// The seconds in `Retry-After`.
    seconds: u16,
}

impl Slowdown {
    /// Calls the limiting server and checks the wait, and that a 403 is final.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
        let (status, tries) = match self.limit {
            Limit::Forbidden => (403, 1),
            Limit::TooMany => (429, 3),
        };
        let seconds = self.seconds.to_string();
        let limited = case
            .route(Method::GET, "/repos/o/r/actions/runs/7", |_, then| {
                then.status(status).header("retry-after", seconds);
            })
            .await;
        let answer = case.github(support::TOKEN)?.workflow_run(RunId(7)).await;
        let wait = Duration::from_secs(u64::from(self.seconds));
        let limit = GitHubError::RateLimited(Some(RetryAfter(wait)));
        let failed = answer.err().map(|error| error.to_string());
        assert_eq!(failed, Some(limit.to_string()));
        assert_eq!(limited.calls_async().await, tries);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rate_limit_names_its_wait_and_a_403_is_not_retried() {
    check!()
        .with_type::<Slowdown>()
        .for_each(|slowdown| Block::on(slowdown.check()));
}

/// A zipball whose redirect names another host.
struct Redirect;

impl Redirect {
    /// Downloads `archive` through the redirect, checking the token stays.
    async fn download(archive: &[u8]) -> Result<(), Failure> {
        let case = Case::open();
        let bearer = format!("Bearer {}", support::TOKEN);
        let port = Case::port();
        let elsewhere =
            format!("http://localhost:{port}{}/archive", case.prefix());
        let redirect = case
            .route(Method::GET, "/repos/o/r/zipball/abc", |when, then| {
                when.header("authorization", bearer);
                then.status(302).header("location", elsewhere);
            })
            .await;
        let served = case
            .route(Method::GET, "/archive", |when, then| {
                when.header_missing("authorization");
                then.status(200).body(archive);
            })
            .await;
        let repo = RepoSlug {
            owner: Owner("o".to_owned()),
            name: RepoName("r".to_owned()),
        };
        let github = case.github(support::TOKEN)?;
        let got = github.zipball(&repo, &GitRef("abc".to_owned())).await?;
        assert_eq!(got, Zipball(archive.to_vec().into()));
        assert_eq!(redirect.calls_async().await, 1);
        assert_eq!(served.calls_async().await, 1);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_token_never_follows_a_redirect_to_another_host() {
    check!()
        .with_type::<Vec<u8>>()
        .for_each(|archive| Block::on(Redirect::download(archive)));
}

/// A list operation whose example response GitHub's description carries.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Listing {
    /// An organization's runner groups.
    RunnerGroups,
    /// The runners of one runner group.
    RunnersInGroup,
    /// An organization's runners.
    RunnersForOrg,
    /// A repository's runners.
    RunnersForRepo,
    /// A repository's workflow runs.
    WorkflowRuns,
}

impl Listing {
    /// The example and the array in it that holds the items.
    fn example(self) -> (&'static str, &'static str) {
        match self {
            Self::RunnerGroups => (support::RUNNER_GROUPS, "runner_groups"),
            Self::RunnersInGroup => (support::RUNNERS_IN_GROUP, "runners"),
            Self::RunnersForOrg => (support::RUNNERS_FOR_ORG, "runners"),
            Self::RunnersForRepo => (support::RUNNERS_FOR_REPO, "runners"),
            Self::WorkflowRuns => (support::WORKFLOW_RUNS, "workflow_runs"),
        }
    }

    /// How many items the example holds.
    fn items(self) -> usize {
        let (text, key) = self.example();
        Example::json(text)
            .get(key)
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len)
    }

    /// How many items octocrab's models read out of the example.
    fn parsed(self) -> Result<usize, serde_json::Error> {
        let (text, key) = self.example();
        let items = Example::json(text).get(key).cloned().unwrap_or_default();
        Ok(match self {
            Self::RunnerGroups => Self::count::<Group>(items)?,
            Self::RunnersInGroup
            | Self::RunnersForOrg
            | Self::RunnersForRepo => Self::count::<SelfHostedRunner>(items)?,
            Self::WorkflowRuns => Self::count::<Run>(items)?,
        })
    }

    /// How many `T` the JSON array holds.
    fn count<T: serde::de::DeserializeOwned>(
        items: serde_json::Value,
    ) -> Result<usize, serde_json::Error> {
        Ok(serde_json::from_value::<Vec<T>>(items)?.len())
    }

    /// Serves the example and reads it through the client.
    async fn read(self) -> Result<usize, Failure> {
        let case = Case::open();
        let github = case.github(support::TOKEN)?;
        let group = RunnerGroupName("Default".to_owned());
        let query = RunQuery::new(WorkflowPath(
            ".github/workflows/build.yml".to_owned(),
        ));
        let org = Owner("o".to_owned());
        case.serve("/orgs/o/actions/runner-groups", support::RUNNER_GROUPS)
            .await;
        case.serve(
            "/orgs/o/actions/runner-groups/1/runners",
            support::RUNNERS_IN_GROUP,
        )
        .await;
        case.serve("/repos/o/r/actions/runners", support::RUNNERS_FOR_REPO)
            .await;
        case.serve("/repos/o/r/actions/runs", support::WORKFLOW_RUNS)
            .await;
        Ok(match self {
            Self::RunnersForRepo | Self::RunnersForOrg => {
                github.repo_runners().await?.len()
            }
            Self::RunnerGroups | Self::RunnersInGroup => {
                github.runner_group_runners(&org, &group).await?.len()
            }
            Self::WorkflowRuns => github.workflow_runs(&query).await?.len(),
        })
    }
}

#[test]
fn each_list_example_deserializes_into_the_generated_types() {
    check!().with_type::<Listing>().for_each(|listing| {
        assert_eq!(listing.parsed().ok(), Some(listing.items()));
        assert!(listing.items() > 0);
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn each_example_is_read_through_the_client() {
    check!().with_type::<Listing>().for_each(|listing| {
        let found = Block::on(listing.read())?;
        assert!(found > 0 && found <= listing.items());
        Ok::<_, Failure>(())
    });
}

/// A call about one workflow run.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Single {
    /// Reading the run.
    Read,
    /// Cancelling a run that is going.
    Cancel,
    /// Cancelling a run that has finished.
    CancelFinished,
}

impl Single {
    /// The run the server knows, and where it lives.
    const RUN: RunId = RunId(30_433_642);
    const BASE: &str = "/repos/o/r/actions/runs/30433642";

    /// Serves the run and its cancellation, which fails for a finished run.
    async fn serve(self, case: &Case) {
        let status = if matches!(self, Self::CancelFinished) {
            409
        } else {
            202
        };
        let agent = concat!("turboshard/", env!("CARGO_PKG_VERSION"));
        case.route(Method::GET, Self::BASE, |when, then| {
            when.header("user-agent", agent)
                .header("x-github-api-version", "2022-11-28");
            then.status(200).body(support::WORKFLOW_RUN);
        })
        .await;
        let cancel = format!("{}/cancel", Self::BASE);
        case.route(Method::POST, &cancel, |_, then| {
            then.status(status).body("{}");
        })
        .await;
    }

    /// Makes the call against a server answering as GitHub's examples do.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open();
        let github = case.github(support::TOKEN)?;
        let run = Self::RUN;
        self.serve(&case).await;
        match self {
            Self::Read => {
                let found = github.workflow_run(run).await?;
                assert_eq!((found.id, found.attempt), (run, RunAttempt(1)));
            }
            Self::Cancel => github.cancel_run(run).await?,
            Self::CancelFinished => {
                let refused = github.cancel_run(run).await;
                assert!(matches!(
                    refused,
                    Err(GitHubError::Status(HttpStatus(409)))
                ));
            }
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn one_run_is_read_and_cancelled() {
    check!()
        .with_type::<Single>()
        .for_each(|call| Block::on(call.check()));
}
