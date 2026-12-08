//! The bodies of the workspace properties, where each one runs one generated
//! case.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::MatrixEntry;

use super::matrix_entries::build_package_entries;
use crate::TurboError;
use crate::cache::CacheLookup;
use crate::graph::{GraphWalk, PackageManagerCheck, TaskGraph};
use crate::lib_tests::helpers::FixtureWorkspace;
use crate::lib_tests::helpers::git_clone::GitClone;
use crate::lib_tests::helpers::test_failure::TestFailure;
use crate::scheduler::CapabilityReadiness;
use crate::shard::{
    ShardExit, ShardOptions, ShardOutcome, ShardSignals, ShardTurboRun,
};

/// Runs `entry` in `root` with no signals and with `readiness` as the setups.
pub(crate) async fn run_quietly(
    root: AbsoluteSystemPathBuf,
    entry: &MatrixEntry,
    readiness: Arc<dyn CapabilityReadiness>,
    options: ShardOptions,
) -> Result<ShardOutcome, TestFailure> {
    let signals = ShardSignals::with_in_process_signals();
    let run = ShardTurboRun::new(root, entry, readiness, options);
    Ok(Box::pin(run.execute_tasks(&signals)).await?)
}

impl FixtureWorkspace {
    /// Loads with both walks, and checks that they agree and that
    /// `verify_walks` says so.
    pub(crate) async fn walks_agree(&self) -> Result<(), TestFailure> {
        let written = self.write_workspace()?;
        let shared = written
            .load_graph(&written.root_dir(), GraphWalk::Shared)
            .await?;
        let stock = written
            .load_graph(&written.root_dir(), GraphWalk::Stock)
            .await?;
        assert_eq!(shared.graph, stock.graph);
        let hashes: Vec<_> = shared.graph.task_hashes().collect();
        let scripted = shared.graph.collect_scripted_hashes();
        assert!(scripted.iter().all(|hash| hashes.contains(&hash)));
        let options = written.load_options(GraphWalk::Shared);
        shared
            .graph
            .verify_walks(written.turbo_root()?, options)
            .await?;
        let options = written.load_options(GraphWalk::Stock);
        stock
            .graph
            .verify_walks(written.turbo_root()?, options)
            .await?;
        let options = written.load_options(GraphWalk::Shared);
        let empty = TaskGraph::default();
        let outcome = empty.verify_walks(written.turbo_root()?, options).await;
        let disagrees =
            matches!(outcome, Err(TurboError::WalksDisagree { .. }));
        assert_eq!(disagrees, shared.graph.tasks.iter().next().is_some());
        Ok(())
    }

    /// Loads a workspace with no package manager, which only a skipped check
    /// allows.
    pub(crate) async fn skips_manager_check(&self) -> Result<(), TestFailure> {
        let written = self.write_workspace()?;
        let manifest = r#"{"name":"root","private":true}"#;
        tokio::fs::write(written.root_dir().join("package.json"), manifest)
            .await?;
        let root = written.turbo_root()?;
        let load = |check: PackageManagerCheck| {
            let mut options = written.load_options(GraphWalk::Shared);
            options.package_manager = check;
            TaskGraph::load_graph(root.clone(), options)
        };
        let required = load(PackageManagerCheck::Required).await;
        let skipped = load(PackageManagerCheck::Skipped).await;
        assert!(required.is_err(), "{required:?}");
        assert!(skipped.is_ok(), "{skipped:?}");
        Ok(())
    }
    /// Runs one shard per package in clones, then loads in a fresh clone and
    /// checks that the cache holds every scripted task.
    pub(crate) async fn clones_fill_the_cache(
        &self,
    ) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let origin = written.root_dir();
        let loaded = written.load_graph(&origin, GraphWalk::Shared).await?;
        let hashes = loaded.graph.task_hashes().cloned().collect::<Vec<_>>();
        let before = loaded.cache.lookup_hashes(&hashes).await;
        assert!(before.values().all(|lookup| *lookup == CacheLookup::Miss));
        let tasks = fixture.list_tasks(written.case);
        for entry in build_package_entries(&loaded.graph, &tasks) {
            let signals = ShardSignals::with_in_process_signals();
            let ran = written.run_in_clone(&entry, &signals).await?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        let fresh = GitClone::clone_repository(&written.root_dir())?;
        let fresh_root = fresh.root_path();
        let again = written.load_graph(&fresh_root, GraphWalk::Shared).await?;
        let scripted = loaded.graph.collect_scripted_hashes();
        let after = again.cache.lookup_hashes(&scripted).await;
        assert!(after.values().all(|l| matches!(l, CacheLookup::Hit(_))));
        Ok(())
    }
}
