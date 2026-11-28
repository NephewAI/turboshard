//! `defer-to` when the other run can't be used: nothing is left out.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{Case, Failure, Setup, Workspace};

/// Why the run to defer to can't be used.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Unusable {
    /// GitHub can't be asked.
    NoGithub,
    /// GitHub doesn't know the run.
    NoRun,
    /// The run stored no plan.
    NoPlan,
    /// The run's stored plan isn't a plan.
    BadPlan,
}

#[test]
fn a_run_that_cant_be_deferred_to_leaves_nothing_out() {
    check!()
        .exhaustive()
        .with_type::<Unusable>()
        .for_each(|why| {
            let workspace = Workspace::single();
            let case = Case::open(&workspace)?;
            let setup = Setup::run(4002).input("defer-to", "4001");
            let setup = match why {
                Unusable::NoGithub => setup,
                Unusable::NoRun => setup.with_github(),
                Unusable::NoPlan => {
                    case.serve_run(4001);
                    setup.with_github()
                }
                Unusable::BadPlan => {
                    case.serve_run(4001);
                    case.store_plan(4001, &"not a plan")?;
                    setup.with_github()
                }
            };
            let outcome = case.plan(&setup)?;
            assert_eq!(outcome.planned(), workspace.scripted(case.id));
            assert!(outcome.deferred().is_empty());
            Ok::<(), Failure>(())
        });
}
