//! Plans that learn from earlier runs: cache hits, weights and recent plans.

use rstest::rstest;
use std::time::{Duration, Instant};

use super::helpers::plan_workspaces::{
    Arrange, CHAIN, PlanCase, PlanSetup, SINGLE,
};

#[test]
fn after_running_every_task_a_plan_plans_nothing_unless_forced() {
    let case = PlanCase::open(&CHAIN);
    let first = case.plan(&PlanSetup::for_run(1));
    case.run_shards(&first.entries());
    let second = case.plan(&PlanSetup::for_run(2));
    assert_eq!(second.planned_ids(), Vec::<String>::new());
    assert_eq!(second.output("empty"), "true");
    assert_eq!(second.file["skipped"]["cache_hits"], 5);
    let all = case.plan(&PlanSetup::for_run(4).with_input("scope", "all"));
    assert_eq!(all.planned_ids(), first.planned_ids());
    let setup = PlanSetup::for_run(3).with_input("force", "true");
    let forced = case.plan(&setup);
    assert_eq!(forced.planned_ids(), first.planned_ids());
}

const STORED: u64 = 3001;
const NEWER: u64 = 3010;

#[rstest]
#[case::newest_run_stored_it(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent(&[STORED]);
        setup
    },
    true,
    0
)]
#[case::newer_run_stored_nothing(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent(&[NEWER, STORED]);
        setup
    },
    true,
    0
)]
#[case::newer_run_stored_garbage(
    |case: &PlanCase, setup: PlanSetup| {
        case.store_plan(NEWER, &"not a plan");
        case.serve_recent(&[NEWER, STORED]);
        setup
    },
    true,
    0
)]
#[case::no_listed_run_stored_one(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent(&[NEWER]);
        setup
    },
    false,
    0
)]
#[case::listing_refused(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent_trouble(Duration::ZERO, 500);
        setup
    },
    false,
    0
)]
#[case::listing_slow(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent_after(&[STORED], Duration::from_millis(2500));
        setup
    },
    true,
    2400
)]
#[case::cache_slow(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_recent(&[NEWER, STORED]);
        let api = case.serve_slow_cache(Duration::from_secs(5));
        setup.with_variable("TURBO_API", &api)
    },
    false,
    0
)]
fn the_weights_come_from_the_newest_listed_run_whose_plan_is_stored(
    #[case] serve: Arrange,
    #[case] weighed: bool,
    #[case] min_wait_ms: u64,
) {
    let case = PlanCase::open(&SINGLE);
    let first = case.plan(&PlanSetup::for_run(STORED));
    case.run_shards(&first.entries());
    let setup = serve(&case, PlanSetup::for_run(3002));
    case.write("packages/p0/src/index.txt", "edited\n");
    let started = Instant::now();
    let second = case.plan(&setup);
    assert!(started.elapsed() >= Duration::from_millis(min_wait_ms));
    assert_eq!(second.is_weighed_from(&first, STORED), weighed);
}

#[test]
fn a_newer_run_whose_shards_never_ran_leaves_the_weights_of_the_older_run() {
    let case = PlanCase::open(&SINGLE);
    let first = case.plan(&PlanSetup::for_run(STORED));
    case.run_shards(&first.entries());
    case.serve_recent(&[NEWER, STORED]);
    case.write("packages/p0/src/index.txt", "edited\n");
    case.plan(&PlanSetup::for_run(NEWER));
    case.write("packages/p0/src/index.txt", "edited again\n");
    let third = case.plan(&PlanSetup::for_run(3011));
    assert!(third.is_weighed_from(&first, STORED));
}

#[test]
fn a_run_whose_shards_never_ran_leaves_the_weights_to_the_defaults() {
    let case = PlanCase::open(&SINGLE);
    let first = case.plan(&PlanSetup::for_run(STORED));
    case.serve_recent(&[STORED]);
    case.write("packages/p0/src/index.txt", "edited\n");
    let second = case.plan(&PlanSetup::for_run(3002));
    assert!(!second.is_weighed_from(&first, STORED));
}

const BRANCH_RUN: u64 = 3100;
const MAIN_RUN: u64 = 3200;
const QUEUE_RUN: u64 = 3300;
const BASE_RUN: u64 = 3400;

/// The event of the merge queue entry of pull request 12.
const QUEUE_EVENT: &str = r#"{"merge_group": {
    "head_ref": "refs/heads/gh-readonly-queue/main/pr-12-d84d1c4d"
}}"#;

/// The `GITHUB_REF_NAME` that a case's steps run on.
const OWN_BRANCH: &str = "7/merge";

#[rstest]
#[case::this_branch_beats_a_newer_main_run(
    |case: &PlanCase, setup: PlanSetup| {
        let own = [BRANCH_RUN];
        case.serve_listing("push", Some(OWN_BRANCH), &own);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[QUEUE_RUN]);
        setup
    },
    BRANCH_RUN,
    "this branch's run 3100"
)]
#[case::main_when_the_branch_has_none(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_listing("push", Some(OWN_BRANCH), &[]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[QUEUE_RUN]);
        setup
    },
    MAIN_RUN,
    "the default branch's run 3200"
)]
#[case::the_merge_queue_last(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_listing("push", Some(OWN_BRANCH), &[]);
        case.serve_listing("push", Some("main"), &[]);
        case.serve_listing("merge_group", None, &[QUEUE_RUN]);
        setup
    },
    QUEUE_RUN,
    "a merge queue run 3300"
)]
#[case::a_pull_request_looks_up_its_head_branch(
    |case: &PlanCase, setup: PlanSetup| {
        let event = r#"{"pull_request": {"head": {"ref": "feature"}}}"#;
        let path = case.write_temp("event.json", event);
        let listing = [BRANCH_RUN];
        case.serve_listing("pull_request", Some("feature"), &listing);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "pull_request")
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
    },
    BRANCH_RUN,
    "this branch's run 3100"
)]
#[case::the_base_branch_when_this_branch_has_none(
    |case: &PlanCase, setup: PlanSetup| {
        let event = r#"{"pull_request": {"head": {"ref": "feature"}}}"#;
        let path = case.write_temp("event.json", event);
        case.serve_listing("pull_request", Some("feature"), &[]);
        case.serve_branch_listing("stack", &[BASE_RUN]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "pull_request")
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
            .with_variable("GITHUB_BASE_REF", "stack")
    },
    BASE_RUN,
    "the base branch's run 3400"
)]
#[case::a_queue_entry_looks_up_the_branch_of_its_pull_request(
    |case: &PlanCase, setup: PlanSetup| {
        let path = case.write_temp("event.json", QUEUE_EVENT);
        case.serve_pull(12, "feature");
        case.serve_listing("pull_request", Some("feature"), &[BRANCH_RUN]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[QUEUE_RUN]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "merge_group")
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
    },
    BRANCH_RUN,
    "this branch's run 3100"
)]
#[case::a_queue_entry_whose_pull_request_cannot_be_read(
    |case: &PlanCase, setup: PlanSetup| {
        let path = case.write_temp("event.json", QUEUE_EVENT);
        case.serve_listing("push", Some("main"), &[]);
        case.serve_listing("merge_group", None, &[QUEUE_RUN]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "merge_group")
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
    },
    QUEUE_RUN,
    "a merge queue run 3300"
)]
#[case::a_push_leaves_out_the_base_branch(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_listing("push", Some(OWN_BRANCH), &[]);
        case.serve_branch_listing("stack", &[BASE_RUN]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup.with_variable("GITHUB_BASE_REF", "stack")
    },
    MAIN_RUN,
    "the default branch's run 3200"
)]
#[case::a_base_that_is_the_default_branch_is_its_own_tier(
    |case: &PlanCase, setup: PlanSetup| {
        let event = r#"{"pull_request": {"head": {"ref": "feature"}}}"#;
        let path = case.write_temp("event.json", event);
        case.serve_listing("pull_request", Some("feature"), &[]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_branch_listing("main", &[BASE_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "pull_request")
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
            .with_variable("GITHUB_BASE_REF", "main")
    },
    MAIN_RUN,
    "the default branch's run 3200"
)]
#[case::a_manual_run_takes_any_run_of_its_branch(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_branch_listing(OWN_BRANCH, &[BRANCH_RUN]);
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup.with_variable("GITHUB_EVENT_NAME", "workflow_dispatch")
    },
    BRANCH_RUN,
    "this branch's run 3100"
)]
#[case::a_manual_run_on_the_default_branch_takes_its_pushes(
    |case: &PlanCase, setup: PlanSetup| {
        case.serve_listing("push", Some("main"), &[MAIN_RUN]);
        case.serve_branch_listing("main", &[BRANCH_RUN]);
        case.serve_listing("merge_group", None, &[]);
        setup
            .with_variable("GITHUB_EVENT_NAME", "workflow_dispatch")
            .with_variable("GITHUB_REF_NAME", "main")
    },
    MAIN_RUN,
    "the default branch's run 3200"
)]
fn the_weights_come_from_the_most_accurate_tier_that_stored_a_plan(
    #[case] serve: Arrange,
    #[case] winner: u64,
    #[case] logged: &str,
) {
    let case = PlanCase::open(&SINGLE);
    let first = case.plan(&PlanSetup::for_run(STORED));
    case.run_shards(&first.entries());
    for run in [BRANCH_RUN, MAIN_RUN, QUEUE_RUN, BASE_RUN] {
        case.store_plan(run, &first.file);
    }
    let setup = serve(&case, PlanSetup::for_run(3002));
    case.write("packages/p0/src/index.txt", "edited\n");
    let second = case.plan(&setup);
    assert!(second.is_weighed_from(&first, winner), "{}", second.phases);
    let phase = second
        .phases
        .lines()
        .find(|line| line.contains("looked for the recent plan"));
    assert!(phase.is_some_and(|line| line.contains(logged)), "{phase:?}");
}
