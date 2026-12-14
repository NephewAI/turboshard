//! The jobs that other unfinished runs of a workflow have queued, and when
//! they cannot be known.

use camino::Utf8Path;
use httpmock::{Method, Mock};
use jiff::Timestamp;
use rstest::rstest;
use serde_json::Value;
use turboshard_plan::{QueuedJob, RunId};

use super::{BUILD_FILE, BUILD_RUNS};
use crate::github::GitHubError;
use crate::lib_tests::helpers::mock_github::{
    self, MockGithub, make_job_example, make_list_answer, make_run_example_in,
};

/// The run that asks, whose own jobs never count.
const OWN: u64 = 9;

/// The id of the first of the runs that a case makes in bulk, clear of `OWN`.
const FIRST_OPEN: u64 = 100;

/// The id of the run after the first of them.
const SECOND_OPEN: u64 = 101;

/// A run of the workflow as its id and status.
type RunRow = (u64, &'static str);

/// A job as its run, its status and its comma-separated labels.
type JobRow = (u64, &'static str, &'static str);

/// The moment the read looks back from.
fn since() -> Timestamp {
    Timestamp::from_second(1_800_000_000).unwrap()
}

/// Serves the first page of the workflow's runs in `status`, as the runs of
/// `runs` in that status, and returns the route.
async fn serve_runs_in(
    case: MockGithub,
    status: &str,
    runs: &[RunRow],
) -> Mock<'static> {
    let listed: Vec<Value> = runs
        .iter()
        .filter(|(_, own)| *own == status)
        .map(|(id, status)| make_run_example_in(*id, status))
        .collect();
    let created = format!(">={}", since().strftime("%Y-%m-%dT%H:%M:%SZ"));
    let body = make_list_answer("workflow_runs", &listed, listed.len());
    let path = case.repo_path(BUILD_RUNS);
    case.add_route(Method::GET, &path, |when, then| {
        when.query_param("status", status)
            .query_param("created", created)
            .query_param("per_page", "100");
        then.status(200).body(body);
    })
    .await
}

/// Serves the queued and the running runs of `runs`, and the `jobs` of each
/// run that another unfinished run's read lists.
async fn serve_runs(case: MockGithub, runs: &[RunRow], jobs: &[JobRow]) {
    for status in ["queued", "in_progress"] {
        serve_runs_in(case, status, runs).await;
    }
    let others = runs
        .iter()
        .filter(|(id, status)| *id != OWN && *status != "completed");
    for (id, _) in others {
        serve_run_jobs(case, *id, jobs).await;
    }
}

/// Serves the jobs of `jobs` that belong to run `id`, as its latest attempt.
async fn serve_run_jobs(case: MockGithub, id: u64, jobs: &[JobRow]) {
    let listed: Vec<Value> = jobs
        .iter()
        .filter(|(run, _, _)| *run == id)
        .zip(1..)
        .map(|((_, status, labels), number)| {
            let labels: Vec<_> = labels.split(',').collect();
            make_job_example(number, status, &labels)
        })
        .collect();
    let body = make_list_answer("jobs", &listed, listed.len());
    let path = case.repo_path(&format!("/actions/runs/{id}/jobs"));
    case.add_route(Method::GET, &path, |when, then| {
        when.query_param("filter", "latest")
            .query_param("per_page", "100");
        then.status(200).body(body);
    })
    .await;
}

/// Reads the queued jobs of the workflow, as the run that is `OWN`.
async fn read_queued(case: MockGithub) -> Result<Vec<QueuedJob>, GitHubError> {
    let github = case.github_client(mock_github::TOKEN);
    let workflow = Utf8Path::new(BUILD_FILE);
    github.queued_jobs(workflow, since(), RunId(OWN)).await
}

/// Lists the comma-separated labels of each job, in order.
fn list_job_labels(jobs: Vec<QueuedJob>) -> Vec<String> {
    let join = |job: QueuedJob| {
        let labels: Vec<_> =
            job.labels.iter().map(ToString::to_string).collect();
        labels.join(",")
    };
    jobs.into_iter().map(join).collect()
}

#[rstest]
#[case::queued_jobs_of_other_runs(
    &[(1, "in_progress"), (2, "queued")],
    &[
        (1, "queued", "trx"),
        (1, "in_progress", "trx"),
        (2, "completed", "trx"),
        (2, "queued", "self-hosted,trx"),
    ],
    &["self-hosted,trx", "trx"],
)]
#[case::no_queued_jobs(
    &[(1, "in_progress")],
    &[(1, "in_progress", "trx"), (1, "completed", "trx")],
    &[],
)]
#[case::the_asking_run_and_finished_runs_are_left_out(
    &[(OWN, "in_progress"), (1, "completed"), (2, "in_progress")],
    &[(OWN, "queued", "trx"), (1, "queued", "trx"), (2, "queued", "box")],
    &["box"],
)]
#[case::runs_that_wait_for_approval_are_left_out(
    &[(1, "waiting")],
    &[(1, "queued", "trx")],
    &[],
)]
#[case::no_runs(&[], &[], &[])]
#[tokio::test(flavor = "multi_thread")]
async fn the_queued_jobs_of_other_unfinished_runs_are_listed_with_labels(
    #[case] runs: &[RunRow],
    #[case] jobs: &[JobRow],
    #[case] expected: &[&str],
) {
    let case = MockGithub::open_case();
    serve_runs(case, runs, jobs).await;
    let found = list_job_labels(read_queued(case).await.unwrap());
    assert_eq!(found, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_listing_and_each_runs_jobs_are_asked_for_once() {
    let case = MockGithub::open_case();
    let runs = [(1, "queued"), (2, "in_progress"), (3, "in_progress")];
    let queued = serve_runs_in(case, "queued", &runs).await;
    let running = serve_runs_in(case, "in_progress", &runs).await;
    let mut served = Vec::new();
    for (id, _) in &runs {
        let path = case.repo_path(&format!("/actions/runs/{id}/jobs"));
        let body = make_list_answer("jobs", &[], 0);
        served.push(case.serve_body(&path, body).await);
    }
    read_queued(case).await.unwrap();
    assert_eq!(queued.calls_async().await, 1);
    assert_eq!(running.calls_async().await, 1);
    for mock in served {
        assert_eq!(mock.calls_async().await, 1);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_jobs_list_of_several_pages_is_read_to_its_end() {
    let case = MockGithub::open_case();
    let list = [make_run_example_in(1, "queued")];
    let body = make_list_answer("workflow_runs", &list, 1);
    case.serve_body(&case.repo_path(BUILD_RUNS), body).await;
    let path = case.repo_path("/actions/runs/1/jobs");
    for (page, status, first, count) in
        [("1", "in_progress", 1, 100), ("2", "queued", 101, 3)]
    {
        let jobs: Vec<Value> = (first..)
            .take(count)
            .map(|id| make_job_example(id, status, &["trx"]))
            .collect();
        let body = make_list_answer("jobs", &jobs, 103);
        case.add_route(Method::GET, &path, |when, then| {
            when.query_param("page", page);
            then.status(200).body(body);
        })
        .await;
    }
    let found = list_job_labels(read_queued(case).await.unwrap());
    assert_eq!(found.len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_first_page_of_runs_is_read() {
    let case = MockGithub::open_case();
    let list = [make_run_example_in(1, "queued")];
    let body = make_list_answer("workflow_runs", &list, 250);
    case.serve_body(&case.repo_path(BUILD_RUNS), body).await;
    let jobs = [make_job_example(1, "queued", &["trx"])];
    let body = make_list_answer("jobs", &jobs, 1);
    let path = case.repo_path("/actions/runs/1/jobs");
    case.serve_body(&path, body).await;
    let found = list_job_labels(read_queued(case).await.unwrap());
    assert_eq!(found, ["trx"]);
}

/// Serves the list of `open` unfinished runs, and a list of no jobs for each
/// run but `refused`.
async fn serve_open_runs(case: MockGithub, open: usize, refused: u64) {
    let ids = (FIRST_OPEN..).take(open);
    let list: Vec<Value> = ids
        .clone()
        .map(|id| make_run_example_in(id, "queued"))
        .collect();
    let body = make_list_answer("workflow_runs", &list, list.len());
    case.serve_body(&case.repo_path(BUILD_RUNS), body).await;
    for id in ids.filter(|id| *id != refused) {
        let body = make_list_answer("jobs", &[], 0);
        let path = case.repo_path(&format!("/actions/runs/{id}/jobs"));
        case.serve_body(&path, body).await;
    }
}

#[rstest]
#[case::thirty_open_runs_are_read(30, true)]
#[case::thirty_one_open_runs_are_too_many(31, false)]
#[tokio::test(flavor = "multi_thread")]
async fn more_than_thirty_other_unfinished_runs_are_not_read(
    #[case] open: usize,
    #[case] read: bool,
) {
    let case = MockGithub::open_case();
    serve_open_runs(case, open, 0).await;
    assert_eq!(read_queued(case).await.is_ok(), read);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_jobs_list_that_fails_leaves_the_queue_unknown() {
    let case = MockGithub::open_case();
    serve_open_runs(case, 2, SECOND_OPEN).await;
    let path = case.repo_path(&format!("/actions/runs/{SECOND_OPEN}/jobs"));
    case.serve_refusal(Method::GET, &path, 500).await;
    assert!(read_queued(case).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_run_list_that_fails_leaves_the_queue_unknown() {
    let case = MockGithub::open_case();
    let path = case.repo_path(BUILD_RUNS);
    case.serve_refusal(Method::GET, &path, 500).await;
    assert!(read_queued(case).await.is_err());
}
