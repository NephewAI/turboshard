//! `defer-to` leaves nothing out when the other run cannot be used.

use rstest::rstest;

use super::helpers::plan_workspaces::{Arrange, PlanCase, PlanSetup, SINGLE};

#[rstest]
#[case::github_unreachable(|_: &PlanCase, setup: PlanSetup| {
    setup.with_variable("GITHUB_API_URL", "")
})]
#[case::run_unknown(|_: &PlanCase, setup: PlanSetup| setup)]
#[case::run_stored_no_plan(|case: &PlanCase, setup: PlanSetup| {
    case.serve_run(4001);
    setup
})]
#[case::stored_plan_invalid(|case: &PlanCase, setup: PlanSetup| {
    case.serve_run(4001);
    case.store_plan(4001, &"not a plan");
    setup
})]
fn a_run_that_cant_be_deferred_to_leaves_nothing_out(#[case] arrange: Arrange) {
    let case = PlanCase::open(&SINGLE);
    let setup = PlanSetup::for_run(4002).with_input("defer-to", "4001");
    let outcome = case.plan(&arrange(&case, setup));
    assert_eq!(outcome.planned_ids(), ["p0#build", "p0#test"]);
    assert!(outcome.deferred_ids().is_empty());
}
