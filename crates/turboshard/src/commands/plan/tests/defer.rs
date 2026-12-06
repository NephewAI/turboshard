//! `defer-to`: what the second run leaves out.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{CaseBudget, Failure, PlanCase, PlanSetup, PlanWorkspace};

/// How many workspaces the property runs.
static DEFERRALS: CaseBudget = CaseBudget::with_few_cases();

/// How the second run's workspace differs from the first's.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum DeferChange {
    /// Nothing.
    Nothing,
    /// The last package's source.
    LastPackage,
}

impl DeferChange {
    /// Makes the change, and gives the tasks the second plan must still run.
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
        .for_each(|(workspace, change)| {
            if !DEFERRALS.spend_case() {
                return Ok(());
            }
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
