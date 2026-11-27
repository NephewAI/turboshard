//! Paging, retries, redirects and GitHub's own examples, against a mock.

use std::collections::BTreeSet;
use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;
use bytes::Bytes;
use http_body_util::{BodyExt, Full};
use httpmock::Method;
use octocrab::models::actions::SelfHostedRunner;
use octocrab::models::workflows::Run;
use serde_json::Value;

pub(super) mod support;

use support::{Block, Case, Example, Failure, Raw};

use super::request::{Limit as ReadLimit, Refused};
use super::wire::Group;
use super::{
    BodyError, Deadline, GitHubError, GitRef, HttpStatus, Owner, RetryAfter,
    RunAttempt, RunId, RunQuery, RunnerGroupName, WorkflowPath, Zipball,
};

/// The listing of the workflow every case asks about, below its repository.
const BUILD_RUNS: &str =
    "/actions/workflows/.github%2Fworkflows%2Fbuild.yml/runs";

/// A deadline no case comes near.
const PATIENT: Deadline = Deadline(Duration::from_secs(30));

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
            let path = case.repo("/actions/runners");
            case.route(Method::GET, &path, |when, then| {
                when.query_param("per_page", "100")
                    .query_param("page", page.to_string());
                then.status(200).body(body);
            })
            .await;
        }
    }

    /// The example runner numbered `number`.
    fn runner(number: usize) -> Value {
        Example::runner(number, &format!("runner-{number}"))
    }

    /// Reads the list and checks every runner came once, in order.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
        self.serve(&case).await;
        let runners = case.github(support::TOKEN)?.repo_runners().await?;
        case.close().await;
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

/// A list that shifts while it is read: pages repeat items, totals move.
#[derive(Debug, TypeGenerator)]
struct Shifting {
    /// How many distinct runners the pages hold between them.
    #[generator(1..=300)]
    distinct: u16,
    /// How many items each page repeats from the page before.
    #[generator(0..=20)]
    repeats: u8,
    /// How far each page's total strays from the distinct count.
    strays: [i8; 10],
}

impl Shifting {
    /// The runner numbers page `page`, from 1, lists.
    fn page(&self, page: usize) -> Vec<usize> {
        let step = 100_usize.saturating_sub(usize::from(self.repeats));
        let first = page.saturating_sub(1).saturating_mul(step);
        let last = first.saturating_add(100).min(usize::from(self.distinct));
        (first..last).collect()
    }

    /// The total page `page`, from 1, reports.
    fn total(&self, page: usize) -> usize {
        let stray = self.strays.get(page.saturating_sub(1)).copied();
        usize::from(self.distinct)
            .saturating_add_signed(isize::from(stray.unwrap_or(0)))
    }

    /// What a read should return: each runner once, until a total is met.
    fn expected(&self) -> Vec<usize> {
        let mut held: Vec<usize> = Vec::new();
        for page in 1..=10 {
            let listed = self.page(page);
            let fresh = listed.iter().filter(|number| !held.contains(number));
            held.extend(fresh.copied().collect::<BTreeSet<_>>());
            if listed.is_empty() || held.len() >= self.total(page) {
                break;
            }
        }
        held
    }

    /// Serves all ten pages, each with its own total.
    async fn serve(&self, case: &Case) {
        for page in 1..=10 {
            let runners: Vec<_> =
                self.page(page).into_iter().map(Paging::runner).collect();
            let body = Example::list("runners", &runners, self.total(page));
            let path = case.repo("/actions/runners");
            case.route(Method::GET, &path, |when, then| {
                when.query_param("page", page.to_string());
                then.status(200).body(body);
            })
            .await;
        }
    }

    /// Reads the list and checks it against the model.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
        self.serve(&case).await;
        let runners = case.github(support::TOKEN)?.repo_runners().await?;
        case.close().await;
        let names: Vec<_> =
            runners.into_iter().map(|runner| runner.name.0).collect();
        let expected: Vec<_> = self
            .expected()
            .into_iter()
            .map(|number| format!("runner-{number}"))
            .collect();
        assert_eq!(names, expected);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_runner_listed_twice_counts_once_whatever_the_totals_say() {
    check!()
        .with_type::<Shifting>()
        .for_each(|shifting| Block::on(shifting.check()));
}

/// Which of two groups of one name comes first in the listing.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Order {
    /// The organization's own group, then the inherited one.
    OwnFirst,
    /// The inherited enterprise group, then the organization's own.
    InheritedFirst,
}

impl Order {
    /// An organization's group listing entry.
    fn group(id: u8, inherited: bool) -> Value {
        let groups = Example::first(support::RUNNER_GROUPS, "runner_groups");
        let fields = [
            ("id", Value::from(id)),
            ("name", Value::from("shared")),
            ("inherited", Value::from(inherited)),
        ];
        Example::with(groups, fields)
    }

    /// Reads the runners of group `shared`, which two groups are named.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open();
        let (own, inherited) = (Self::group(10, false), Self::group(20, true));
        let groups = match self {
            Self::OwnFirst => [own, inherited],
            Self::InheritedFirst => [inherited, own],
        };
        let listing = Example::list("runner_groups", &groups, 2);
        case.serve(&case.org("/actions/runner-groups"), listing)
            .await;
        for (id, name) in [(10, "own"), (20, "inherited")] {
            let runners =
                Example::list("runners", &[Example::runner(1, name)], 1);
            let path =
                case.org(&format!("/actions/runner-groups/{id}/runners"));
            case.serve(&path, runners).await;
        }
        let github = case.github(support::TOKEN)?;
        let org = Owner(case.slug().owner.0);
        let group = RunnerGroupName("shared".to_owned());
        let found = github.runner_group_runners(&org, &group).await?;
        let names: Vec<_> =
            found.into_iter().map(|runner| runner.name.0).collect();
        assert_eq!(names, ["own"]);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_group_name_shared_with_an_enterprise_group_means_the_organizations()
{
    check!()
        .with_type::<Order>()
        .exhaustive()
        .for_each(|order| Block::on(order.check()));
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
        let case = Case::open();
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

/// A 403 that names how much of the quota is left.
#[derive(Debug, TypeGenerator)]
struct Quota {
    /// The `x-ratelimit-remaining` it carries.
    remaining: u8,
}

impl Quota {
    /// Calls the server and checks only a spent quota is a rate limit.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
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

/// A zipball whose redirect names another host.
struct Redirect;

impl Redirect {
    /// Downloads `archive` through the redirect, checking the token stays.
    async fn download(archive: &[u8]) -> Result<(), Failure> {
        let case = Case::open();
        let bearer = format!("Bearer {}", support::TOKEN);
        let port = Case::port();
        let target = case.other("/archive");
        let elsewhere = format!("http://localhost:{port}{target}");
        let redirect = case
            .route(Method::GET, &case.repo("/zipball/abc"), |when, then| {
                when.header("authorization", bearer);
                then.status(302).header("location", elsewhere);
            })
            .await;
        let served = case
            .route(Method::GET, &target, |when, then| {
                when.header_missing("authorization");
                then.status(200).body(archive);
            })
            .await;
        let github = case.github(support::TOKEN)?;
        let at = GitRef("abc".to_owned());
        let got = github.zipball(&case.slug(), &at, PATIENT).await?;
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
            .and_then(Value::as_array)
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
        items: Value,
    ) -> Result<usize, serde_json::Error> {
        Ok(serde_json::from_value::<Vec<T>>(items)?.len())
    }

    /// Serves every example under the case's own paths.
    async fn serve(case: &Case) {
        let runs = Example::headed_by(
            Example::first(support::WORKFLOW_RUNS, "workflow_runs"),
            &case.slug().to_string(),
        );
        case.serve(&case.org("/actions/runner-groups"), support::RUNNER_GROUPS)
            .await;
        case.serve(
            &case.org("/actions/runner-groups/1/runners"),
            support::RUNNERS_IN_GROUP,
        )
        .await;
        case.serve(&case.repo("/actions/runners"), support::RUNNERS_FOR_REPO)
            .await;
        case.serve(
            &case.repo(BUILD_RUNS),
            Example::list("workflow_runs", &[runs], 1),
        )
        .await;
    }

    /// Serves the example and reads it through the client.
    async fn read(self) -> Result<usize, Failure> {
        let case = Case::open();
        Self::serve(&case).await;
        let github = case.github(support::TOKEN)?;
        let group = RunnerGroupName("Default".to_owned());
        let query = RunQuery::new(WorkflowPath(
            ".github/workflows/build.yml".to_owned(),
        ));
        let org = Owner(case.slug().owner.0);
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

/// Where a listed run's code came from.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Origin {
    /// This repository.
    Own,
    /// This repository, as GitHub's mixed-case name for it.
    OwnShouting,
    /// A pull request from a fork's `main`, as GitHub's example would list it.
    Fork,
    /// A pull request from a fork that has been deleted since.
    Deleted,
}

impl Origin {
    /// The run numbered `id` as GitHub lists it in a case's repository.
    fn json(self, id: usize, case: &Case) -> Value {
        let id = u64::try_from(id).unwrap_or(0);
        let own = case.slug().to_string();
        let run = Example::run(id, &own);
        match self {
            Self::Own => run,
            Self::OwnShouting => Example::headed_by(run, &own.to_uppercase()),
            Self::Fork => Example::with(
                Example::json(support::FORK_RUN),
                [("id", Value::from(id))],
            ),
            Self::Deleted => {
                Example::with(run, [("head_repository", Value::Null)])
            }
        }
    }

    /// Whether the run belongs in a listing of this repository's own runs.
    fn is_own(self) -> bool {
        matches!(self, Self::Own | Self::OwnShouting)
    }
}

/// A listing that mixes this repository's runs with other repositories'.
#[derive(Debug, TypeGenerator)]
struct Mixed {
    /// Where each listed run came from.
    origins: [Origin; 8],
}

impl Mixed {
    /// Lists the runs and checks only this repository's come back.
    async fn check(&self) -> Result<(), Failure> {
        let case = Case::open();
        let runs: Vec<_> = (1..)
            .zip(self.origins)
            .map(|(id, origin)| origin.json(id, &case))
            .collect();
        let body = Example::list("workflow_runs", &runs, runs.len());
        case.serve(&case.repo(BUILD_RUNS), body).await;
        let query = RunQuery::new(WorkflowPath(
            ".github/workflows/build.yml".to_owned(),
        ));
        let found = case.github(support::TOKEN)?.workflow_runs(&query).await?;
        let found: Vec<_> = found.into_iter().map(|run| run.id.0).collect();
        let own: Vec<_> = (1..)
            .zip(self.origins)
            .filter(|(_, origin)| origin.is_own())
            .map(|(id, _)| id)
            .collect();
        assert_eq!(found, own);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn only_runs_of_this_repositorys_own_code_are_listed() {
    check!()
        .with_type::<Mixed>()
        .for_each(|mixed| Block::on(mixed.check()));
}

/// A call about one workflow run.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Single {
    /// Reading the run.
    Read,
    /// Cancelling a run that is going.
    Cancel,
    /// Cancelling a run that has finished, or that a retry already cancelled.
    CancelFinished,
}

impl Single {
    /// The run the server knows.
    const RUN: RunId = RunId(30_433_642);

    /// Serves the run and its cancellation, which is a 409 for a finished run.
    async fn serve(self, case: &Case) {
        let status = if matches!(self, Self::CancelFinished) {
            409
        } else {
            202
        };
        let base = case.repo("/actions/runs/30433642");
        case.serve(&base, support::WORKFLOW_RUN).await;
        let cancel = format!("{base}/cancel");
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
async fn one_run_is_read_and_cancelled_even_when_already_cancelled() {
    check!()
        .with_type::<Single>()
        .for_each(|call| Block::on(call.check()));
}

/// A request, as far as its headers go.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Verb {
    /// A GET.
    Get,
    /// A POST.
    Post,
}

impl Verb {
    /// Sends the request and checks each header went once, with our agent.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open();
        let github = Raw::github(&case)?;
        match self {
            Self::Get => drop(github.workflow_run(RunId(1), PATIENT).await?),
            Self::Post => github.cancel_run(RunId(1), PATIENT).await?,
        }
        let seen = Raw::seen(&case);
        assert_eq!(seen.len(), 1);
        let agent = concat!("turboshard/", env!("CARGO_PKG_VERSION"));
        for sent in seen {
            assert_eq!(sent.count("user-agent"), 1);
            assert_eq!(sent.count("x-github-api-version"), 1);
            assert_eq!(sent.agents, [agent]);
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn each_request_carries_one_user_agent_and_one_api_version() {
    check!()
        .with_type::<Verb>()
        .exhaustive()
        .for_each(|verb| Block::on(verb.check()));
}

/// Something that goes wrong before or while a request is on the wire.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Fault {
    /// A token that is not a valid header value.
    BadToken,
    /// A request target that is not a URI.
    BadUri,
    /// A server that closes the connection without answering.
    Dropped,
}

impl Fault {
    /// Makes the request fail this way and reads what octocrab reports.
    async fn error(self) -> Result<octocrab::Error, Failure> {
        let (case, token) = match self {
            Self::BadToken => (Case::open(), "bad\ntoken"),
            Self::BadUri => (Case::open(), support::TOKEN),
            Self::Dropped => (Case::named("drop"), support::TOKEN),
        };
        let github =
            Raw::github(&case)?.with_token(super::Token(token.into()))?;
        let target = match self {
            Self::BadUri => "http://[".to_owned(),
            _ => case.repo("/actions/runs/1"),
        };
        let answer = github.octo._get(target).await;
        answer
            .err()
            .ok_or_else(|| Failure::Setup("the request succeeded".to_owned()))
    }

    /// Checks only a lost connection is worth trying again.
    async fn check(self) -> Result<(), Failure> {
        let retried = Refused::from(self.error().await?).transient;
        assert_eq!(retried, matches!(self, Self::Dropped));
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn only_a_lost_connection_is_a_transient_octocrab_error() {
    check!()
        .with_type::<Fault>()
        .exhaustive()
        .for_each(|fault| Block::on(fault.check()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_connection_is_tried_three_times() {
    check!().with_type::<Verb>().exhaustive().for_each(|verb| {
        let case = Case::named("drop");
        let github = Raw::github(&case)?;
        let failed = Block::on(async {
            match verb {
                Verb::Get => github.workflow_run(RunId(1), PATIENT).await.err(),
                Verb::Post => github.cancel_run(RunId(1), PATIENT).await.err(),
            }
        });
        assert!(matches!(failed, Some(GitHubError::Client(_))));
        assert_eq!(Raw::seen(&case).len(), 3);
        Ok::<_, Failure>(())
    });
}

/// A call that takes a deadline.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Call {
    /// Reading a run.
    Read,
    /// Cancelling a run.
    Cancel,
    /// Downloading a zipball.
    Zipball,
}

impl Call {
    /// Calls a server that stalls, with a deadline it outruns.
    async fn check(self) -> Result<(), Failure> {
        let case = Case::open();
        let stall = Duration::from_secs(2);
        let deadline = Deadline(Duration::from_millis(100));
        let (method, path) = match self {
            Self::Read => (Method::GET, case.repo("/actions/runs/1")),
            Self::Cancel => (Method::POST, case.repo("/actions/runs/1/cancel")),
            Self::Zipball => (Method::GET, case.repo("/zipball/abc")),
        };
        case.serve_slowly(method, &path, stall, WORKFLOW_RUN).await;
        let github = case.github(support::TOKEN)?;
        let at = GitRef("abc".to_owned());
        let failed = match self {
            Self::Read => github.workflow_run(RunId(1), deadline).await.err(),
            Self::Cancel => github.cancel_run(RunId(1), deadline).await.err(),
            Self::Zipball => {
                github.zipball(&case.slug(), &at, deadline).await.err()
            }
        };
        let late = GitHubError::TimedOut(deadline);
        let failed = failed.map(|error| error.to_string());
        assert_eq!(failed, Some(late.to_string()));
        Ok(())
    }
}

/// An example body, as the stalled server answers.
const WORKFLOW_RUN: &str = support::WORKFLOW_RUN;

#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_outruns_its_deadline_is_timed_out() {
    check!()
        .with_type::<Call>()
        .exhaustive()
        .for_each(|call| Block::on(call.check()));
}

/// A body of one size against one limit.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Size {
    /// An API answer as large as the limit allows.
    ApiAtLimit,
    /// An API answer one byte over.
    ApiOver,
    /// A zipball one byte over its limit.
    ZipballOver,
}

impl Size {
    /// The limit the body is read under.
    fn limit(self) -> ReadLimit {
        match self {
            Self::ApiAtLimit | Self::ApiOver => ReadLimit::Api,
            Self::ZipballOver => ReadLimit::Zipball,
        }
    }

    /// Reads a body of this size, checking the limit's verdict.
    async fn check(self) {
        let limit = self.limit();
        let size = match self {
            Self::ApiAtLimit => limit.bytes(),
            Self::ApiOver | Self::ZipballOver => {
                limit.bytes().saturating_add(1)
            }
        };
        let body = Full::new(Bytes::from(vec![0_u8; size]))
            .map_err(|never| match never {})
            .boxed();
        let read = limit.read(body).await;
        match self {
            Self::ApiAtLimit => {
                assert_eq!(read.map(|bytes| bytes.len()).ok(), Some(size));
            }
            Self::ApiOver | Self::ZipballOver => {
                assert!(matches!(read, Err(BodyError::TooLarge)));
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_over_its_limit_is_too_large_and_one_at_it_is_read() {
    check!()
        .with_type::<Size>()
        .exhaustive()
        .for_each(|size| Block::on(size.check()));
}
