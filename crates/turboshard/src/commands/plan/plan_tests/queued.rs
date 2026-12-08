//! A profile whose only pool is a full fixed fleet queues or stops.

use super::helpers::plan_workspaces::{
    FleetPlace, PlanCase, PlanSetup, Reply, SINGLE,
};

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

#[test]
fn a_full_fleet_that_fails_stops_the_plan() {
    let case = open_full_fleet("fail");
    assert!(case.attempt_plan(&PlanSetup::for_run(6001)).is_err());
}
