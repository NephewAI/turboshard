//! The recent-plan lookup picks the run whose plan supplies the weights.

use std::time::{Duration, Instant};

use rstest::rstest;

use super::helpers::plan_workspaces::{Arrange, PlanCase, PlanSetup, SINGLE};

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
        case.serve_recent_trouble(Duration::from_millis(2500), 200);
        setup
    },
    false,
    1500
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
fn a_run_whose_shards_never_ran_leaves_the_weights_to_the_defaults() {
    let case = PlanCase::open(&SINGLE);
    let first = case.plan(&PlanSetup::for_run(STORED));
    case.serve_recent(&[STORED]);
    case.write("packages/p0/src/index.txt", "edited\n");
    let second = case.plan(&PlanSetup::for_run(3002));
    assert!(!second.is_weighed_from(&first, STORED));
}
