//! Every way the plan fails or degrades, and the setups it accepts or refuses.

use rstest::rstest;

use turboshard_turbo::CacheMock;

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
    "unclosed bracket '['",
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
#[case::bad_temp_turbo_json(
    |case: &PlanCase, setup: PlanSetup| {
        case.write_temp("turbo.json", "{");
        setup
    },
    "couldn't open the turbo remote cache",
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

const STEPS: &str = "capabilities:\n  s:\n    steps:\n";

#[rstest]
#[case::step_with_id(
    "      - id: boom\n        run: echo ${{ secrets.T }}\n",
    6
)]
fn a_refused_setup_fails_at_its_place_in_the_config(
    #[case] step: &str,
    #[case] line: u32,
) {
    let case = PlanCase::open(&SINGLE);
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
#[case::live_cache(serve_working_cache, false, None)]
#[case::closed_cache(
    serve_working_cache,
    true,
    Some("couldn't store the plan")
)]
#[case::refusing_server(
    PlanCase::serve_refusing_cache,
    false,
    Some("doesn't hold the plan")
)]
fn a_failed_store_fails_the_plan_because_the_shards_read_it(
    #[case] serve: fn(&PlanCase) -> String,
    #[case] closed: bool,
    #[case] failure: Option<&str>,
) {
    let case = PlanCase::open(&SINGLE);
    let failed = case.store_plan_failure(serve(&case), closed);
    assert_eq!(failed.is_some(), failure.is_some(), "{failed:?}");
    let said = |text: &str| failed.as_deref().is_some_and(|f| f.contains(text));
    assert!(failure.is_none_or(said), "{failed:?}");
}

/// Gives the API URL of the cache that keeps what it is sent.
fn serve_working_cache(_: &PlanCase) -> String {
    CacheMock::shared_instance().api_url()
}
