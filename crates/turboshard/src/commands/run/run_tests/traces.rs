//! Shard runs that record traces and store them in the mock Actions cache.

use rstest::rstest;
use tracing_subscriber::filter::LevelFilter;
use turboshard_plan::PlanStore;

use super::helpers::{CONFIG, PASS, RunCase, RunEvent, WAITS};
use crate::lib_tests::helpers::CaptureBuffer;
use crate::logging::LoggingSetup;

/// The trace entries the mock cache reserves are named with this prefix.
const TRACE_ENTRY: &str = "turboshard-traces-";

#[test]
fn a_shard_whose_trace_store_cannot_open_still_passes() {
    let config = format!("{CONFIG}traces:\n  record: 1/1\n");
    let case = RunCase::open_with_config(&[PASS], &config);
    let entry = case.entry(&[]);
    let variables = case.runner_variables(RunEvent::Unlisted);
    case.run_with_store(&entry, PlanStore::Actions, variables)
        .expect("the shard passes without a place to store traces");
    assert!(case.has_task_run(0));
}

#[rstest]
#[case::a_sampled_run_stores_the_trace_of_its_task(
    "traces:\n  record: 1/1\n",
    1
)]
#[case::an_unsampled_run_stores_none("", 0)]
#[case::a_run_that_traces_other_tasks_stores_none(
    "traces:\n  record: 1/1\n  tasks: [lint]\n",
    0
)]
fn a_shard_run_stores_the_traces_of_a_sampled_run_only(
    #[case] traces: &str,
    #[case] stored: usize,
) {
    let case = RunCase::open_with_config(&[PASS], &format!("{CONFIG}{traces}"));
    let entry = case.entry(&[]);
    case.serve_actions_plan(std::slice::from_ref(&entry));
    let mocks = case.serve_trace_store(TRACE_ENTRY);
    let seen = CaptureBuffer::default();
    let logging = LoggingSetup::with_level(LevelFilter::WARN);
    let subscriber = logging.build_subscriber(seen.clone());
    tracing::subscriber::with_default(subscriber, || {
        case.run_from_store(
            &entry,
            PlanStore::Actions,
            case.actions_variables(),
        )
    })
    .expect("the shard passes");
    assert!(case.has_task_run(0));
    assert_eq!(mocks.reserve.calls(), stored);
    assert_eq!(mocks.upload.calls(), stored);
    assert_eq!(mocks.commit.calls(), stored);
    let tally = format!("traces: {stored} stored, 0 held back, 0 failed");
    assert_eq!(seen.written_text().contains(&tally), stored > 0);
}

#[test]
fn a_shard_still_running_has_stored_the_traces_of_its_finished_tasks() {
    let config = format!("{CONFIG}traces:\n  record: 1/1\n");
    let case = RunCase::open_with_config(&[PASS, WAITS], &config);
    let entry = case.entry(&[]);
    let finished = case.tasks(&[0]).pop_first().expect("a task");
    let (found, ran) = case.read_traces_midway(&entry, &finished);
    ran.expect("the shard passes");
    assert!(found.matched.contains_key(&finished), "{:?}", found.missed);
}
