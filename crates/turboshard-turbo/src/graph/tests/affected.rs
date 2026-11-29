//! The affected scope against an uncommitted edit.

use crate::tests::support::CaseCount;
use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::AffectedScope;

use crate::graph::{GraphWalk, TaskGraph};
use crate::tests::support::{
    BlockOn, CaseBudget, FixtureWorkspace, TestFailure, WorkspaceEdit,
};

/// How many workspaces the property writes.
static CASES: CaseBudget = CaseBudget::with_cases(CaseCount::MANY);

/// A workspace and an uncommitted edit to it.
#[derive(Debug, Clone, TypeGenerator)]
struct EditedWorkspace(FixtureWorkspace, WorkspaceEdit);

impl EditedWorkspace {
    /// Loads against `HEAD` and checks every task's scope.
    async fn check_affected_scope(&self) -> Result<(), TestFailure> {
        let Self(fixture, edit) = self;
        let written = fixture.write_workspace()?;
        edit.apply_to_root(&written.root_dir(), fixture.package_count())?;
        let mut options = written.load_options(GraphWalk::Shared);
        options.affected_base = Some(String::from("HEAD"));
        let loaded =
            TaskGraph::load_graph(written.turbo_root()?, options).await?;
        let edited = edit.package_index(fixture.package_count());
        let package = format!("c{}-p{edited}", written.case);
        let tasks = &loaded.graph.tasks;
        for (key, task) in tasks {
            let unaffected = task.scope == AffectedScope::Unaffected;
            assert!(!unaffected || key.package.to_string() != package);
            let deps = task.deps.iter().filter_map(|dep| tasks.get(dep.0));
            let deps = deps.map(|(_, dep)| dep);
            let held = deps
                .clone()
                .all(|dep| dep.scope == AffectedScope::Unaffected);
            assert!(
                !unaffected || held,
                "{key:?} has an affected prerequisite"
            );
        }
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_affects_its_package_and_never_the_prerequisites_of_the_rest() {
    check!().with_type::<EditedWorkspace>().for_each(|edited| {
        if CASES.spend_case() {
            let outcome = BlockOn::run_case(edited.check_affected_scope());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
