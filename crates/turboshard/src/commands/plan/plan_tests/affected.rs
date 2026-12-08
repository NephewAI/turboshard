//! `select: affected` plans the tasks of packages changed since the base.

use rstest::rstest;

use super::helpers::plan_workspaces::{CHAIN, PlanCase, PlanSetup};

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
