//! `defer-to`: what the second run leaves out.

use crate::tests::support::CaseCount;
use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::support::{Case, CaseBudget, Failure, Setup, Workspace};

/// How many workspaces the property runs.
static DEFERRALS: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);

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
        case: &Case,
        workspace: &Workspace,
    ) -> Result<BTreeSet<String>, Failure> {
        let Self::LastPackage = self else {
            return Ok(BTreeSet::new());
        };
        let last = workspace.count().saturating_sub(1);
        case.write(&format!("packages/p{last}/src/index.txt"), "edited\n")?;
        let name = |n: usize, task: &str| format!("c{}-p{n}#{task}", case.id);
        let reach = workspace.reach(last);
        let builds = reach.into_iter().map(|n| name(n, "build"));
        let own = [name(last, "build"), name(last, "test")];
        Ok(own.into_iter().chain(builds).collect())
    }
}

#[test]
fn defer_to_leaves_out_exactly_the_shared_tasks_and_puts_them_in_left() {
    check!().with_type::<(Workspace, DeferChange)>().for_each(
        |(workspace, change)| {
            if !DEFERRALS.spend_case() {
                return Ok(());
            }
            let workspace = workspace.passing();
            let case = Case::open(&workspace)?;
            case.plan(&Setup::run(4001))?;
            case.serve_run(4001);
            let staying = change.make_deferred_plan(&case, &workspace)?;
            let setup = Setup::run(4002).input("defer-to", "4001");
            let second = case.plan(&setup)?;
            let scripted = workspace.scripted(case.id);
            let left: BTreeSet<_> =
                scripted.difference(&staying).cloned().collect();
            assert_eq!(second.planned(), staying);
            let deferred = second.deferred();
            assert!(deferred.is_superset(&left));
            let extra = deferred.difference(&left);
            assert!(extra.into_iter().all(|id| id.ends_with("#build")));
            assert_eq!(second.listed("left")?, deferred);
            assert_eq!(second.listed("matrices")?, staying);
            Ok::<(), Failure>(())
        },
    );
}
