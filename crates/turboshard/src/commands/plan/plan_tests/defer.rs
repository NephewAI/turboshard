//! Properties of `defer-to`, which leaves out the tasks that the other run
//! already plans.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::plan_workspaces::{
    Failure, PlanCase, PlanSetup, PlanWorkspace,
};

/// How the workspace of the second run differs from the workspace of the first
/// run.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum DeferChange {
    /// The workspace does not change.
    Nothing,
    /// The source of the last package changes.
    LastPackage,
}

impl DeferChange {
    /// Makes the change and gives the tasks that the second plan must still
    /// run.
    fn make_deferred_plan(
        self,
        case: &PlanCase,
        workspace: &PlanWorkspace,
    ) -> Result<BTreeSet<String>, Failure> {
        let Self::LastPackage = self else {
            return Ok(BTreeSet::new());
        };
        let last = workspace.count_packages().saturating_sub(1);
        case.write(&format!("packages/p{last}/src/index.txt"), "edited\n")?;
        let name = |n: usize, task: &str| format!("c{}-p{n}#{task}", case.id);
        let reach = workspace.reach_from(last);
        let builds = reach.into_iter().map(|n| name(n, "build"));
        let own = [name(last, "build"), name(last, "test")];
        Ok(own.into_iter().chain(builds).collect())
    }
}

#[test]
fn defer_to_leaves_out_exactly_the_shared_tasks_and_puts_them_in_left() {
    check!()
        .with_type::<(PlanWorkspace, DeferChange)>()
        .with_iterations(3)
        .for_each(|(workspace, change)| {
            let workspace = workspace.with_passing_tasks();
            let case = PlanCase::open_case(&workspace)?;
            case.plan_with(&PlanSetup::for_run(4001))?;
            case.serve_run(4001);
            let staying = change.make_deferred_plan(&case, &workspace)?;
            let setup = PlanSetup::for_run(4002).with_input("defer-to", "4001");
            let second = case.plan_with(&setup)?;
            let scripted = workspace.scripted_tasks(case.id);
            let left: BTreeSet<_> =
                scripted.difference(&staying).cloned().collect();
            assert_eq!(second.planned_task_ids(), staying);
            let deferred = second.deferred_task_ids();
            assert!(deferred.is_superset(&left));
            let extra = deferred.difference(&left);
            assert!(extra.into_iter().all(|id| id.ends_with("#build")));
            assert_eq!(second.list_task_ids("left")?, deferred);
            assert_eq!(second.list_task_ids("matrices")?, staying);
            Ok::<(), Failure>(())
        });
}
