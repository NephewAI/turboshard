//! The affected scope of a loaded graph against an uncommitted edit.

use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::AffectedScope;

use crate::graph::{GraphWalk, TaskGraph};
use crate::lib_tests::helpers::workspace_runs::{
    FixtureWorkspace, TestFailure, WorkspaceEdit, block_on_case,
};

/// A workspace together with an uncommitted edit to it.
#[derive(Debug, Clone, TypeGenerator)]
struct EditedWorkspace(FixtureWorkspace, WorkspaceEdit);

impl EditedWorkspace {
    /// Loads the graph against `HEAD` and checks every task's affected scope.
    async fn check_affected_scope(&self) -> Result<(), TestFailure> {
        let Self(fixture, edit) = self;
        let written = fixture.write_workspace()?;
        edit.apply_to_root(&written.root_dir(), fixture.package_count())?;
        let mut options = written.load_options(GraphWalk::Shared);
        options.affected_base = Some(String::from("HEAD"));
        let loaded =
            TaskGraph::load_graph(written.turbo_root()?, options).await?;
        let edited = edit.package_index(fixture.package_count());
        let dependents = fixture.collect_dependents(edited);
        let names = fixture.collect_package_names(written.case);
        loaded.graph.tasks.iter().for_each(|(key, task)| {
            let package = key.package.to_string();
            let at = names.iter().position(|name| *name == package);
            let expected = at.is_some_and(|at| dependents.contains(&at));
            let affected = task.scope == AffectedScope::Affected;
            assert_eq!(affected, expected, "{key:?}");
        });
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_edit_affects_exactly_its_package_and_the_packages_depending_on_it()
{
    check!()
        .with_type::<EditedWorkspace>()
        .with_iterations(24)
        .for_each(|edited| {
            let outcome = block_on_case(edited.check_affected_scope());
            assert!(outcome.is_ok(), "{outcome:?}");
        });
}
