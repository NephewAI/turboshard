//! The setups that the plan refuses at their config position, and those it
//! accepts.

use rstest::rstest;

use super::helpers::plan_workspaces::{PlanCase, PlanSetup, SINGLE};

const SECRET_ACTION: &str = concat!(
    "name: bad\ndescription: bad\nruns:\n  using: composite\n  steps:\n",
    "    - run: echo ${{ secrets.T }}\n      shell: bash\n"
);

const STEPS: &str = "capabilities:\n  s:\n    steps:\n";

#[rstest]
#[case::step_with_id(
    "      - id: boom\n        run: echo ${{ secrets.T }}\n",
    false,
    6
)]
#[case::missing_action("      - uses: $/.github/actions/ghost\n", false, 5)]
#[case::bad_local_action("      - uses: $/.github/actions/bad\n", true, 5)]
fn a_refused_setup_fails_at_its_place_in_the_config(
    #[case] step: &str,
    #[case] has_local_action: bool,
    #[case] line: u32,
) {
    let case = PlanCase::open(&SINGLE);
    if has_local_action {
        case.write(".github/actions/bad/action.yml", SECRET_ACTION);
    }
    case.write_config(&format!("{STEPS}{step}"));
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    let expected = format!(".github/turboshard.yml:{line}");
    assert_eq!(failure.place(), Some(expected), "{:?}", failure.report);
}

#[rstest]
#[case::numbers("true", "5")]
#[case::text("'true'", "'5'")]
fn a_setup_with_a_timeout_and_a_may_fail_flag_is_planned_either_way(
    #[case] may_fail: &str,
    #[case] minutes: &str,
) {
    let case = PlanCase::open(&SINGLE);
    case.write_config(&format!(
        "{STEPS}      - run: echo hi\n        continue-on-error: {may_fail}\n\
         \x20       timeout-minutes: {minutes}\n"
    ));
    let outcome = case.plan(&PlanSetup::for_run(1));
    assert_eq!(outcome.output("tasks"), "2");
}
