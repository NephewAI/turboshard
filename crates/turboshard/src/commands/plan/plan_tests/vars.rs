//! Every template variable must come from the `vars` input.

use super::helpers::plan_workspaces::{PlanCase, PlanSetup, SINGLE};

#[test]
fn a_template_variable_the_vars_input_lacks_fails_the_plan_as_missing() {
    let case = PlanCase::open(&SINGLE);
    case.write_config("env: { X: '{spot}' }\n");
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(failure.report.to_string().contains("spot"));
    let given = PlanSetup::for_run(1).with_input("vars", "spot=on");
    case.plan(&given);
}
