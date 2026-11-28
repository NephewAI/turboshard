//! The affected scope against an uncommitted edit.

use crate::tests::support::Cases;
use bolero::check;
use bolero_generator::TypeGenerator;
use turboshard_plan::{AffectedScope, TaskKey};

use crate::environment::GitRef;
use crate::turbo::graph::{Graph, Walk};
use crate::turbo::tests::support::{
    Block, Budget, Edit, Failure, FixtureWorkspace,
};

/// How many workspaces the property writes.
static CASES: Budget = Budget::of(Cases::MANY);

/// A workspace and an uncommitted edit to it.
#[derive(Debug, Clone, TypeGenerator)]
struct Edited(FixtureWorkspace, Edit);

impl Edited {
    /// Loads against `HEAD` and checks every task's scope.
    async fn check(&self) -> Result<(), Failure> {
        let Self(fixture, edit) = self;
        let written = fixture.write()?;
        edit.apply(&written.root(), fixture.count())?;
        let mut options = written.options(Walk::Shared);
        options.affected_base = Some(GitRef::from("HEAD"));
        let loaded = Graph::load(written.turbo_root()?, options).await?;
        let edited = edit.package(fixture.count());
        let package = format!("c{}-p{edited}", written.case);
        let tasks = &loaded.graph.tasks;
        for (key, task) in tasks {
            let unaffected = task.scope == AffectedScope::Unaffected;
            assert!(!unaffected || key.package.to_string() != package);
            let keys: Vec<&TaskKey> = tasks.keys().collect();
            let deps = task.deps.iter().filter_map(|dep| keys.get(dep.0));
            let deps = deps.filter_map(|key| tasks.get(*key));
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
    check!().with_type::<Edited>().for_each(|edited| {
        if CASES.spend() {
            let outcome = Block::on(edited.check());
            assert!(outcome.is_ok(), "{outcome:?}");
        }
    });
}
