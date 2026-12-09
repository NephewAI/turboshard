//! Every way the plan fails or degrades, and the setups it accepts or refuses.

use rstest::rstest;

use super::helpers::plan_workspaces::{Arrange, PlanCase, PlanSetup, SINGLE};

const BROKEN_SETUP: &str = concat!(
    "capabilities:\n  s:\n    steps:\n",
    "      - run: echo ${{ secrets.T }}\n"
);

fn tag_every_task(case: &PlanCase, tag: &str) {
    let task = format!("{{\"tags\":[\"{tag}\"],\"outputs\":[\"out/**\"]}}");
    let tasks = format!("{{\"tasks\":{{\"build\":{task},\"test\":{task}}}}}");
    case.write("turbo.json", &tasks);
}

#[rstest]
#[case::no_config(
    |_: &PlanCase, setup: PlanSetup| setup.with_input("config", "absent.yml"),
    "couldn't read absent.yml",
    None
)]
#[case::bad_yaml(
    |case: &PlanCase, setup: PlanSetup| {
        case.write(".github/turboshard.yml", "tasks: [");
        setup
    },
    "did not find expected node content",
    Some(".github/turboshard.yml:1")
)]
#[case::missing_var(
    |case: &PlanCase, setup: PlanSetup| {
        case.write_config("env: { X: '{spot}' }\n");
        setup
    },
    "templates read spot",
    None
)]
#[case::unknown_profile(
    |_: &PlanCase, setup: PlanSetup| setup.with_input("profile", "ghost"),
    "profile `ghost` isn't in the config",
    None
)]
#[case::broken_setup(
    |case: &PlanCase, setup: PlanSetup| {
        case.write_config(BROKEN_SETUP);
        setup
    },
    "reads `secrets`",
    Some(".github/turboshard.yml:5")
)]
#[case::bad_turbo_json(
    |case: &PlanCase, setup: PlanSetup| {
        case.write("turbo.json", "{");
        setup
    },
    "Failed to parse turbo.json",
    None
)]
#[case::no_eligible_pool(
    |case: &PlanCase, setup: PlanSetup| {
        case.write_config("capabilities:\n  kvm: { host: true }\n");
        tag_every_task(case, "needs:kvm");
        setup
    },
    "no eligible pool for",
    None
)]
#[case::unknown_needs(
    |case: &PlanCase, setup: PlanSetup| {
        tag_every_task(case, "needs:ghost");
        setup
    },
    "unknown capability `ghost`",
    Some("turbo.json:1")
)]
#[case::relative_workspace(
    |_: &PlanCase, setup: PlanSetup| {
        setup.with_variable("GITHUB_WORKSPACE", "relative/checkout")
    },
    "isn't an absolute path",
    None
)]
fn a_fault_fails_the_plan_naming_a_file_where_it_has_one(
    #[case] fault: Arrange,
    #[case] message: &str,
    #[case] place: Option<&str>,
) {
    let case = PlanCase::open(&SINGLE);
    let setup = fault(&case, PlanSetup::for_run(1));
    let failure = case.attempt_plan(&setup).unwrap_err();
    let report = failure.report.to_string();
    assert!(report.contains(message), "{report}");
    assert_eq!(failure.place().as_deref(), place);
}

#[test]
fn unwritable_outputs_fail_the_plan() {
    let case = PlanCase::open(&SINGLE);
    let failure = case.plan_unwritable(&PlanSetup::for_run(1));
    assert_eq!(failure.place(), None);
}

#[rstest]
#[case::bad_temp_turbo_json(|case: &PlanCase, setup: PlanSetup| {
    case.write_temp("turbo.json", "{");
    setup
})]
#[case::foreign_workflow(|_: &PlanCase, setup: PlanSetup| {
    setup.with_variable(
        "GITHUB_WORKFLOW_REF",
        "other/repo/.github/workflows/ci.yml@refs/heads/main",
    )
})]
fn a_degraded_run_still_plans(#[case] fault: Arrange) {
    let case = PlanCase::open(&SINGLE);
    let setup = fault(&case, PlanSetup::for_run(1));
    assert_eq!(case.plan(&setup).output("tasks"), "2");
}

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

#[rstest]
#[case::live_cache(false, "")]
#[case::closed_cache(true, "::warning::couldn't finish")]
fn a_failed_store_warns_and_the_plan_still_succeeds(
    #[case] closed: bool,
    #[case] warning: &str,
) {
    let warnings = PlanCase::open(&SINGLE).store_plan_warnings(closed);
    assert!(warnings.contains(warning), "{warnings}");
    assert_eq!(warnings.is_empty(), warning.is_empty());
}

#[test]
fn a_template_variable_the_vars_input_lacks_fails_the_plan_as_missing() {
    let case = PlanCase::open(&SINGLE);
    case.write_config("env: { X: '{spot}' }\n");
    let failure = case.attempt_plan(&PlanSetup::for_run(1)).unwrap_err();
    assert!(failure.report.to_string().contains("spot"));
    let given = PlanSetup::for_run(1).with_input("vars", "spot=on");
    case.plan(&given);
}
