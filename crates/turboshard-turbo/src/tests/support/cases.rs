//! The bodies of the workspace properties: each runs one generated case.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::MatrixEntry;

use super::entries::MatrixEntries;
use super::failure::TestFailure;
use super::git::GitFixture;
use super::no_setups::NoSetups;
use super::workspace::FixtureWorkspace;
use crate::cache::CacheLookup;
use crate::graph::{GraphError, GraphWalk, PackageManagerCheck, TaskGraph};
use crate::readiness::CapabilityReadiness;
use crate::shard::{
    ShardExit, ShardOptions, ShardOutcome, ShardRunner, ShardSignals,
};

/// Runs `entry` in `root` with no signals; setups are `readiness`.
pub(crate) async fn quiet_run(
    root: AbsoluteSystemPathBuf,
    entry: &MatrixEntry,
    readiness: Arc<dyn CapabilityReadiness>,
    options: ShardOptions,
) -> Result<ShardOutcome, TestFailure> {
    let signals = ShardSignals::with_in_process_signals();
    let run =
        ShardRunner::run_shard_tasks(root, entry, readiness, options, &signals);
    Ok(Box::pin(run).await?)
}

impl FixtureWorkspace {
    /// Loads with both walks, and checks they agree and `verify` says so.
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
        let scripted = MatrixEntries::collect_scripted_hashes(&shared.graph);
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
            matches!(outcome, Err(GraphError::WalksDisagree { .. }));
        assert_eq!(disagrees, shared.graph.tasks.iter().next().is_some());
        Ok(())
    }

    /// Loads a workspace with no package manager, which only a skip allows.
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
    /// Runs one shard per package in clones, then loads in a fresh clone.
    pub(crate) async fn clones_fill_the_cache(
        &self,
    ) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let origin = written.root_dir();
        let loaded = written.load_graph(&origin, GraphWalk::Shared).await?;
        let hashes = loaded.graph.task_hashes().cloned().collect::<Vec<_>>();
        let before = loaded.cache.lookup_hashes(&hashes).await;
        assert!(before.0.values().all(|lookup| *lookup == CacheLookup::Miss));
        let tasks = fixture.list_tasks(written.case);
        for entry in MatrixEntries::per_package(&loaded.graph, &tasks) {
            let clone = GitFixture::clone_of(&written.root_dir())?;
            let root = GitFixture::clone_root(&clone)?;
            let ran = Box::pin(ShardRunner::run_shard_tasks(
                root,
                &entry,
                Arc::new(NoSetups),
                written.shard_options(),
                &ShardSignals::with_in_process_signals(),
            ))
            .await?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        let fresh = GitFixture::clone_of(&written.root_dir())?;
        let fresh_root = fresh.path().join("clone");
        let again = written.load_graph(&fresh_root, GraphWalk::Shared).await?;
        let scripted = MatrixEntries::collect_scripted_hashes(&loaded.graph);
        let after = again.cache.lookup_hashes(&scripted).await;
        assert!(after.0.values().all(|l| matches!(l, CacheLookup::Hit(_))));
        Ok(())
    }
}
