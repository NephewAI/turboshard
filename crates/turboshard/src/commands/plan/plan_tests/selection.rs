//! Which tasks a plan holds: the affected ones and those `defer-to` leaves out.

use rstest::rstest;

use super::helpers::plan_workspaces::{
    Arrange, CHAIN, PlanCase, PlanSetup, SINGLE,
};

const AFFECTED: &str = "select:\n  run: affected\n";

#[rstest]
#[case::base_in_config(
    "  base: HEAD~1\n",
    None,
    &["p1#build", "p2#build", "p2#test"]
)]
#[case::base_in_event(
    "",
    Some(r#"{"pull_request":{"base":{"sha":"HEAD"}}}"#),
    &[]
)]
fn an_affected_plan_holds_the_tasks_of_what_changed_since_the_base(
    #[case] base: &str,
    #[case] event: Option<&str>,
    #[case] planned: &[&str],
) {
    let case = PlanCase::open(&CHAIN);
    case.write_config(&format!("{AFFECTED}{base}"));
    case.write("packages/p1/src/index.txt", "edited\n");
    let setup = PlanSetup::for_run(1);
    let setup = event.map_or(setup, |event| {
        let path = case.write_temp("event.json", event);
        PlanSetup::for_run(1)
            .with_variable("GITHUB_EVENT_PATH", &path.display().to_string())
    });
    assert_eq!(case.plan(&setup).planned_ids(), planned);
}

#[rstest]
#[case::nothing_changed(
    None,
    &[],
    &["p0#build", "p0#test", "p1#build", "p2#build", "p2#test"],
    &["p0#build", "p0#test", "p1#build", "p2#build", "p2#test"]
)]
#[case::last_package_changed(
    Some("packages/p2/src/index.txt"),
    &["p0#build", "p1#build", "p2#build", "p2#test"],
    &["p0#test"],
    &["p0#build", "p0#test"]
)]
fn defer_to_leaves_out_the_shared_tasks_and_lists_them_as_left(
    #[case] edited: Option<&str>,
    #[case] planned: &[&str],
    #[case] deferred: &[&str],
    #[case] left: &[&str],
) {
    let case = PlanCase::open(&CHAIN);
    case.plan(&PlanSetup::for_run(4001));
    case.serve_run(4001);
    if let Some(file) = edited {
        case.write(file, "edited\n");
    }
    let setup = PlanSetup::for_run(4002).with_input("defer-to", "4001");
    let second = case.plan(&setup);
    assert_eq!(second.planned_ids(), planned);
    assert_eq!(second.deferred_ids(), deferred);
    assert_eq!(second.matrix_ids("left"), left);
}

#[rstest]
#[case::scope_all_plans_every_task(
    "all",
    &["p0#build", "p0#test", "p1#build", "p2#build", "p2#test"]
)]
#[case::an_empty_scope_keeps_the_affected_tasks(
    "",
    &["p2#build", "p2#test"]
)]
fn scope_beats_the_configs_affected_selection_after_an_edit_outside_the_inputs(
    #[case] scope: &str,
    #[case] planned: &[&str],
) {
    let case = PlanCase::open(&CHAIN);
    case.write_config(&format!("{AFFECTED}  base: HEAD~1\n"));
    let first = PlanSetup::for_run(1).with_input("scope", "all");
    case.run_shards(&case.plan(&first).entries());
    case.write("packages/p2/README.md", "edited\n");
    let setup = PlanSetup::for_run(2).with_input("scope", scope);
    assert_eq!(case.plan(&setup).planned_ids(), planned);
}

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
