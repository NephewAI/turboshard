//! The bodies of the workspace properties: each runs one generated case.

use std::sync::Arc;

use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{MatrixEntry, TaskHash};

use super::entries::Entries;
use super::failure::Failure;
use super::git::Git;
use super::no_setups::NoSetups;
use super::workspace::FixtureWorkspace;
use crate::cache::Lookup;
use crate::graph::GraphWalk;
use crate::readiness::Readiness;
use crate::shard::{
    ShardExit, ShardOptions, ShardOutcome, ShardRunner, ShardSignals,
};

/// Runs `entry` in `root` with no signals; setups are `readiness`.
pub(crate) async fn quiet_run(
    root: AbsoluteSystemPathBuf,
    entry: &MatrixEntry,
    readiness: Arc<dyn Readiness>,
    options: ShardOptions,
) -> Result<ShardOutcome, Failure> {
    let signals = ShardSignals::with_no_signals();
    let run = ShardRunner::run(root, entry, readiness, options, &signals);
    Ok(Box::pin(run).await?)
}

impl FixtureWorkspace {
    /// Loads with both walks, and checks they agree and `verify` says so.
    pub(crate) async fn walks_agree(&self) -> Result<(), Failure> {
        let written = self.write()?;
        let shared = written.load(&written.root(), GraphWalk::Shared).await?;
        let stock = written.load(&written.root(), GraphWalk::Stock).await?;
        assert_eq!(shared.graph, stock.graph);
        let options = written.options(GraphWalk::Shared);
        shared.graph.verify(written.turbo_root()?, options).await?;
        let options = written.options(GraphWalk::Stock);
        stock.graph.verify(written.turbo_root()?, options).await?;
        Ok(())
    }

    /// Runs one shard per package in clones, then loads in a fresh clone.
    pub(crate) async fn clones_fill_the_cache(&self) -> Result<(), Failure> {
        let fixture = self.passing();
        let written = fixture.write()?;
        let loaded = written.load(&written.root(), GraphWalk::Shared).await?;
        let hashes: Vec<TaskHash> =
            loaded.graph.task_hashes().cloned().collect();
        let before = loaded.cache.query(&hashes).await;
        assert!(before.0.values().all(|lookup| *lookup == Lookup::Miss));
        let tasks = fixture.tasks(written.case);
        for entry in Entries::per_package(&loaded.graph, &tasks) {
            let clone = Git::clone_of(&written.root())?;
            let root = Git::clone_root(&clone)?;
            let ran = Box::pin(ShardRunner::run(
                root,
                &entry,
                Arc::new(NoSetups),
                written.shard_options(),
                &ShardSignals::with_no_signals(),
            ))
            .await?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        let fresh = Git::clone_of(&written.root())?;
        let fresh_root = fresh.path().join("clone");
        let again = written.load(&fresh_root, GraphWalk::Shared).await?;
        let scripted = Entries::scripted(&loaded.graph);
        let after = again.cache.query(&scripted).await;
        assert!(after.0.values().all(|l| matches!(l, Lookup::Hit(_))));
        Ok(())
    }
}
