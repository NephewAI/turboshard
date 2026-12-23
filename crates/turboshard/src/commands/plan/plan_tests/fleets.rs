//! Fixed fleets: free runners per token, and the queue or stop on a full one.

use rstest::rstest;
use std::time::{Duration, Instant};

use super::helpers::plan_workspaces::{
    CHAIN, FREE, Fleet, FleetPlace, PlanCase, PlanSetup, Queue, Reply, Runner,
    SINGLE,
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
#[case::a_fleet_with_every_runner_offline_counts_nothing(
    Reply::Runners(&[OFFLINE, OFFLINE]), &[Fleet::repository(Run, 0)], &[0], 0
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
#[case::slow_probe_is_waited_for(
    Reply::Slow(&[FREE, FREE, FREE]), &[Fleet::repository(Run, 0)], &[3], 1400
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

#[rstest]
#[case::idle_runners(
    "idle", THREE_FREE, Fleet::group(Run, 1), Queue::Jobs(&[])
)]
#[case::all_busy(
    "busy", Reply::Runners(&[BUSY, BUSY]), Fleet::repository(Run, 0),
    Queue::Jobs(&[])
)]
#[case::queued_jobs_eat_the_count(
    "queued", THREE_FREE, Fleet::group(Run, 0), Queue::Jobs(&["x", "x", "y"])
)]
#[case::a_refused_list(
    "refused", THREE_FREE, Fleet::group(Own(Reply::Refused), 0),
    Queue::Jobs(&[])
)]
#[case::an_empty_list(
    "empty", Reply::Runners(&[]), Fleet::repository(Run, 0), Queue::Jobs(&[])
)]
#[case::an_unreadable_queue(
    "no-queue",
    THREE_FREE,
    Fleet::group(Own(THREE_FREE), 0),
    Queue::Refused
)]
fn each_fleet_logs_what_its_free_count_came_from(
    #[case] name: &str,
    #[case] run: Reply,
    #[case] fleet: Fleet,
    #[case] queue: Queue,
) {
    let case = PlanCase::open(&SINGLE);
    let setup = case.serve_queued_fleets(&run, &[fleet], &queue);
    let phases = case.plan(&setup).phases;
    let lines: Vec<_> = phases
        .lines()
        .filter(|line| line.contains("fleet "))
        .collect();
    insta::assert_snapshot!(name, lines.join("\n"));
}

#[test]
fn the_planned_shards_of_each_pool_are_logged_in_one_line() {
    let case = PlanCase::open(&SINGLE);
    let phases = case.plan(&PlanSetup::for_run(5003)).phases;
    let line = phases.lines().find(|line| line.contains("shards: "));
    assert_eq!(line, Some(" INFO shards: box 1"));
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
fn a_full_fleet_that_fails_stops_the_plan() {
    let case = open_full_fleet("fail");
    let failure = case
        .attempt_plan(&PlanSetup::for_run(6002))
        .expect_err("the plan stops");
    assert!(format!("{:#}", failure.report).contains("full fixed fleet"));
}

const BOX_AND_OVERFLOW: &str = "\
tasks: [build, test]
pools:
  box:
    runs-on: x
    priority: 100
    cost: 0
    capacity: { runner-group: Default, reserve: 1, labels: [x] }
  github:
    runs-on: ubuntu-latest
    priority: 10
    cost: 1
";

#[rstest]
#[case::cold_box_with_two_free_runners(THREE_FREE, 2)]
#[case::offline_box(Reply::Runners(&[OFFLINE, OFFLINE, OFFLINE]), 0)]
fn shards_beyond_the_free_box_runners_overflow_to_the_github_pool(
    #[case] runners: Reply,
    #[case] most_box_shards: usize,
) {
    let case = PlanCase::open(&CHAIN);
    case.write(".github/turboshard.yml", BOX_AND_OVERFLOW);
    case.serve_queue(&Queue::Jobs(&[]));
    case.serve_fleet(FleetPlace::Group, "run-token", &runners);
    let setup = PlanSetup::for_run(6003).with_input("shards", "4");
    let entries = case.plan(&setup).entries();
    let shards_on = |pool: &str| {
        entries
            .iter()
            .filter(|e| e.pool.to_string() == pool)
            .count()
    };
    assert!(shards_on("box") <= most_box_shards);
    assert!(shards_on("github") >= 1);
}

const TWO_FLEETS: &str = "\
tasks: [build, test]
pools:
  small:
    runs-on: x
    priority: 100
    capacity: { runner-group: Default, labels: [x], token-env: POOL_TOKEN_0 }
  large:
    runs-on: y
    capacity: { runner-group: Default, labels: [y], token-env: POOL_TOKEN_1 }
";

const BUSY_LARGE: Runner = Runner { label: "y", ..BUSY };

#[rstest]
#[case::the_first_of_two_equal_fleets(&[BUSY_LARGE], Queue::Jobs(&[]), "small")]
#[case::the_fleet_with_more_runners(
    &[BUSY_LARGE, BUSY_LARGE], Queue::Jobs(&[]), "large"
)]
#[case::not_a_large_fleet_with_a_long_queue(
    &[BUSY_LARGE, BUSY_LARGE], Queue::Jobs(&["y", "y"]), "small"
)]
#[case::the_fleet_with_more_runners_when_the_queue_is_unknown(
    &[BUSY_LARGE, BUSY_LARGE], Queue::Refused, "large"
)]
fn a_shard_queues_on_the_full_fleet_that_starts_it_soonest(
    #[case] large: &'static [Runner],
    #[case] queue: Queue,
    #[case] pool: &str,
) {
    let case = PlanCase::open(&SINGLE);
    case.write(".github/turboshard.yml", TWO_FLEETS);
    case.serve_queue(&queue);
    case.serve_fleet(FleetPlace::Group, "tok-0", &Reply::Runners(&[BUSY]));
    case.serve_fleet(FleetPlace::Group, "tok-1", &Reply::Runners(large));
    let setup = PlanSetup::for_run(6004)
        .with_variable("POOL_TOKEN_0", "tok-0")
        .with_variable("POOL_TOKEN_1", "tok-1");
    let entries = case.plan(&setup).entries();
    let pools: Vec<_> = entries.iter().map(|e| e.pool.to_string()).collect();
    assert_eq!(pools, [pool]);
}

#[test]
fn a_full_fleet_that_queues_plans_its_shards_with_a_note() {
    let case = open_full_fleet("queue");
    let outcome = case.plan(&PlanSetup::for_run(6001));
    assert_eq!(outcome.file["notes"].as_array().map(Vec::len), Some(1));
    assert!(outcome.summary.contains("queue on `f0`"));
}

#[rstest]
#[case::unset_keeps_every_pool("", &["box", "f0"], false)]
#[case::a_listed_group_stays("Default@1.5", &["box", "f0"], false)]
#[case::a_group_left_out_takes_its_pool_with_it("other", &["box"], true)]
fn the_runner_groups_input_leaves_out_the_pools_of_other_groups(
    #[case] groups: &str,
    #[case] pools: &[&str],
    #[case] warns: bool,
) {
    let case = PlanCase::open(&SINGLE);
    let setup = case
        .serve_fleets(&THREE_FREE, &[Fleet::group(Run, 0)])
        .with_input("runner-groups", groups);
    let outcome = case.plan(&setup);
    let used = outcome.file["pools"].as_array().expect("pools");
    let names: Vec<_> = used.iter().map(|pool| &pool["name"]).collect();
    assert_eq!(names, pools);
    let unknown = "runner group `other` is in no pool";
    assert_eq!(outcome.phases.contains(unknown), warns);
}
