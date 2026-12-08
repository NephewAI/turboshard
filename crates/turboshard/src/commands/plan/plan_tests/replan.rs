//! Plans made after earlier runs use the cache hits and recorded durations.

use super::helpers::plan_workspaces::{CHAIN, PlanCase, PlanSetup};

const VERIFIED: &str = "verify: turbo's stock walk agrees";

#[test]
fn after_running_every_task_a_plan_plans_nothing_unless_forced_and_verified() {
    let case = PlanCase::open(&CHAIN);
    let first = case.plan(&PlanSetup::for_run(1));
    case.run_shards(&first.entries());
    let second = case.plan(&PlanSetup::for_run(2));
    assert_eq!(second.planned_ids(), Vec::<String>::new());
    assert_eq!(second.output("empty"), "true");
    assert_eq!(second.file["skipped"]["cache_hits"], 5);
    let all = case.plan(&PlanSetup::for_run(4).with_input("scope", "all"));
    assert_eq!(all.planned_ids(), first.planned_ids());
    let setup = PlanSetup::for_run(3)
        .with_input("force", "true")
        .with_input("verify", "true");
    let verified = case.plan(&setup);
    assert_eq!(verified.planned_ids(), first.planned_ids());
    assert!(verified.log.contains(VERIFIED), "{}", verified.log);
    assert!(!second.log.contains(VERIFIED), "{}", second.log);
}

#[test]
fn a_task_weighs_what_the_cache_recorded_for_its_hash_in_a_recent_plan() {
    let case = PlanCase::open(&CHAIN);
    let first = case.plan(&PlanSetup::for_run(3001));
    case.run_shards(&first.entries());
    case.serve_recent(&[3001]);
    case.write("packages/p0/src/index.txt", "edited\n");
    let second = case.plan(&PlanSetup::for_run(3002));
    assert!(second.is_weighed_from(&first, 3001), "{}", second.file);
}
