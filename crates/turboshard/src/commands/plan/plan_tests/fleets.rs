//! Fixed fleets: free runners per token, and the queue or stop on a full one.

use rstest::rstest;
use std::time::{Duration, Instant};

use super::helpers::plan_workspaces::{
    FREE, Fleet, FleetPlace, PlanCase, PlanSetup, Queue, Reply, Runner, SINGLE,
    Token::{Own, Run, Unset},
};

const BUSY: Runner = Runner { busy: true, ..FREE };
const OFFLINE: Runner = Runner {
    status: "offline",
    ..FREE
};
const UNLABELLED: Runner = Runner { label: "y", ..FREE };

const THREE_FREE: Reply = Reply::Runners(&[FREE, FREE, FREE]);

#[rstest]
#[case::counts_idle_online_labelled(
    THREE_FREE, &[Fleet::repository(Run, 0)], &[3], 0
)]
#[case::skips_busy_offline_and_unlabelled(
    Reply::Runners(&[FREE, BUSY, OFFLINE, UNLABELLED]),
    &[Fleet::repository(Run, 0)],
    &[1],
    0
)]
#[case::leaves_the_reserve_unclaimed(
    THREE_FREE, &[Fleet::group(Run, 2)], &[1], 0
)]
#[case::reserve_larger_than_the_free_runners(
    THREE_FREE, &[Fleet::repository(Run, 5), Fleet::group(Run, 3)], &[0, 0], 0
)]
#[case::own_token_sees_its_own_runners(
    Reply::Runners(&[]),
    &[Fleet::group(Own(Reply::Runners(&[FREE, FREE])), 0)],
    &[2],
    0
)]
#[case::unset_token_falls_back_to_the_run_token(
    THREE_FREE, &[Fleet::repository(Unset, 0)], &[3], 0
)]
#[case::refused_probe_counts_nothing(
    THREE_FREE, &[Fleet::repository(Own(Reply::Refused), 0)], &[0], 0
)]
#[case::slow_probe_is_given_up_on(
    Reply::Slow, &[Fleet::repository(Run, 0)], &[0], 700
)]
fn a_fleet_counts_its_idle_labelled_runners_as_its_token_sees_them(
    #[case] run: Reply,
    #[case] fleets: &[Fleet],
    #[case] free: &[u16],
    #[case] min_wait_ms: u64,
) {
    let case = PlanCase::open(&SINGLE);
    let setup = case.serve_fleets(&run, fleets);
    let started = Instant::now();
    let outcome = case.plan(&setup);
    assert!(started.elapsed() >= Duration::from_millis(min_wait_ms));
    let pools = outcome.file["pools"].as_array().expect("pools");
    let counted: Vec<_> = pools
        .iter()
        .filter(|pool| pool["name"] != "box")
        .map(|pool| pool["free"].as_u64().expect("a free count"))
        .collect();
    assert_eq!(
        counted,
        free.iter().map(|n| u64::from(*n)).collect::<Vec<_>>()
    );
}

#[rstest]
#[case::each_queued_job_takes_a_runner(Queue::Jobs(&["x", "x"]), 1)]
#[case::jobs_for_other_labels_take_none(Queue::Jobs(&["y", "x"]), 2)]
#[case::more_queued_jobs_than_runners_leave_none(Queue::Jobs(&["x"; 5]), 0)]
#[case::no_queued_jobs(Queue::Jobs(&[]), 3)]
#[case::an_unreadable_queue_leaves_none(Queue::Refused, 0)]
fn a_fleet_loses_a_free_runner_to_each_job_other_runs_have_queued_for_it(
    #[case] queue: Queue,
    #[case] free: u64,
) {
    let case = PlanCase::open(&SINGLE);
    let fleets = [Fleet::group(Run, 0)];
    let setup = case.serve_queued_fleets(&THREE_FREE, &fleets, &queue);
    let outcome = case.plan(&setup);
    let pools = outcome.file["pools"].as_array().expect("pools");
    let pool = pools.iter().find(|pool| pool["name"] == "f0");
    assert_eq!(pool.map(|pool| pool["free"].as_u64()), Some(Some(free)));
}

fn open_full_fleet(on_full: &str) -> PlanCase {
    let case = PlanCase::open(&SINGLE);
    case.write(
        ".github/turboshard.yml",
        &format!(
            "tasks: [build, test]\npools:\n  f0:\n    runs-on: label-0\n    \
             on-full: {on_full}\n    capacity: {{ repo-runners: true }}\n"
        ),
    );
    case.serve_fleet(FleetPlace::Repository, "run-token", &Reply::Refused);
    case
}

#[test]
fn a_full_fleet_that_queues_plans_its_shards_with_a_note() {
    let case = open_full_fleet("queue");
    let outcome = case.plan(&PlanSetup::for_run(6001));
    assert_eq!(outcome.file["notes"].as_array().map(Vec::len), Some(1));
    assert!(outcome.summary.contains("queue on `f0`"));
}
