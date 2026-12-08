//! `defer-to` leaves out the tasks that the other run already plans.

use rstest::rstest;

use super::helpers::plan_workspaces::{CHAIN, PlanCase, PlanSetup};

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
