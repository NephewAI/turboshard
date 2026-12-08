//! Every way the plan fails, and which failures point at a file.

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
