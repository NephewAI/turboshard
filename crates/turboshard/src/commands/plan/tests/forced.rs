//! `force` plans cache hits too; `verify` doesn't change the plan.

use crate::tests::support::CaseCount;
use bolero::check;

use super::support::{Case, CaseBudget, Failure, Setup, Workspace};

/// How many workspaces the property runs.
static FORCED: CaseBudget = CaseBudget::with_cases(CaseCount::FEW);

#[test]
fn a_forced_and_verified_plan_runs_every_task_the_cache_already_holds() {
    check!().with_type::<Workspace>().for_each(|workspace| {
        if !FORCED.spend_case() {
            return Ok(());
        }
        let case = Case::open(workspace)?;
        let first = case.plan(&Setup::run(1))?;
        case.run_shards(&first.entries()?)?;
        let hit = case.plan(&Setup::run(2))?;
        assert!(hit.planned().is_empty());
        let setup =
            Setup::run(3).input("force", "true").input("verify", "true");
        let forced = case.plan(&setup)?;
        assert_eq!(forced.planned(), workspace.scripted(case.id));
        Ok::<(), Failure>(())
    });
}
