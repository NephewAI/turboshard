//! Properties of `defer-to` when the other run cannot be used, so that nothing
//! is left out.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::helpers::plan_workspaces::{
    Failure, PlanCase, PlanSetup, PlanWorkspace,
};

/// The reason the run to defer to cannot be used.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum UnusableDeferral {
    /// GitHub cannot be asked.
    NoGithub,
    /// GitHub does not know the run.
    NoRun,
    /// The run stored no plan.
    NoPlan,
    /// The stored plan of the run is not a valid plan.
    BadPlan,
}

#[test]
fn a_run_that_cant_be_deferred_to_leaves_nothing_out() {
    check!()
        .exhaustive()
        .with_type::<UnusableDeferral>()
        .for_each(|why| {
            let workspace = PlanWorkspace::single_package();
            let case = PlanCase::open_case(&workspace)?;
            let setup = PlanSetup::for_run(4002).with_input("defer-to", "4001");
            let setup = match why {
                UnusableDeferral::NoGithub => {
                    setup.with_variable("GITHUB_API_URL", "")
                }
                UnusableDeferral::NoRun => setup,
                UnusableDeferral::NoPlan => {
                    case.serve_run(4001);
                    setup
                }
                UnusableDeferral::BadPlan => {
                    case.serve_run(4001);
                    case.store_plan(4001, &"not a plan")?;
                    setup
                }
            };
            let outcome = case.plan_with(&setup)?;
            assert_eq!(
                outcome.planned_task_ids(),
                workspace.scripted_tasks(case.id)
            );
            assert!(outcome.deferred_task_ids().is_empty());
            Ok::<(), Failure>(())
        });
}
