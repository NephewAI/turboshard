//! The bodies of the workspace properties: each runs one generated case.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::TaskHash;

use super::edit::Edit;
use super::entries::Entries;
use super::failure::Failure;
use super::git::Git;
use super::no_setups::NoSetups;
use super::place::Place;
use super::workspace::FixtureWorkspace;
use super::written::Written;
use crate::turbo::cache::Lookup;
use crate::turbo::graph::Walk;
use crate::turbo::shard::{Parity, Shard, ShardExit, ShardOutcome};

impl FixtureWorkspace {
    /// Loads with both walks, and checks they agree and `verify` says so.
    pub(in crate::turbo) async fn walks_agree(&self) -> Result<(), Failure> {
        let written = self.write()?;
        let shared = written.load(&written.root(), Walk::Shared).await?;
        let stock = written.load(&written.root(), Walk::Stock).await?;
        assert_eq!(shared.graph, stock.graph);
        let options = written.options(Walk::Shared);
        shared.graph.verify(written.turbo_root()?, options).await?;
        let options = written.options(Walk::Stock);
        stock.graph.verify(written.turbo_root()?, options).await?;
        Ok(())
    }

    /// Runs one shard per package in clones, then loads in a fresh clone.
    pub(in crate::turbo) async fn clones_fill_the_cache(
        &self,
    ) -> Result<(), Failure> {
        let fixture = self.passing();
        let written = fixture.write()?;
        let loaded = written.load(&written.root(), Walk::Shared).await?;
        let hashes: Vec<TaskHash> = loaded.graph.hashes().cloned().collect();
        let before = loaded.cache.query(&hashes).await;
        assert!(before.0.values().all(|lookup| *lookup == Lookup::Miss));
        let tasks = fixture.tasks(written.case);
        for entry in Entries::per_package(&loaded.graph, &tasks) {
            let clone = Git::clone_of(&written.root())?;
            let root = Git::clone_root(&clone)?;
            let options = written.shard_options();
            let ran = Shard::run(root, &entry, Arc::new(NoSetups), options);
            let ran = Box::pin(ran).await?;
            assert_eq!(ran.exit, ShardExit::Passed, "{ran:?}");
        }
        let fresh = Git::clone_of(&written.root())?;
        let fresh_root = fresh.path().join("clone");
        let again = written.load(&fresh_root, Walk::Shared).await?;
        let scripted = Entries::scripted(&loaded.graph);
        let after = again.cache.query(&scripted).await;
        assert!(after.0.values().all(|l| matches!(l, Lookup::Hit(_))));
        Ok(())
    }

    /// Runs every task as one shard; exactly the expected tasks fail.
    pub(in crate::turbo) async fn reports_failures(
        &self,
    ) -> Result<(), Failure> {
        let written = self.write()?;
        let ran = self.run_all(&written).await?;
        let failed: BTreeSet<_> =
            ran.failed.iter().map(|task| task.task_id.clone()).collect();
        let expected = self.expected_failures(written.case);
        assert_eq!(failed, expected);
        assert_eq!(ran.exit == ShardExit::Passed, expected.is_empty());
        Ok(())
    }

    /// Plans every task, edits a clone, and runs the shard there.
    pub(in crate::turbo) async fn drifts(
        &self,
        edit: Edit,
    ) -> Result<(), Failure> {
        let fixture = self.passing();
        let written = fixture.write()?;
        let loaded = written.load(&written.root(), Walk::Shared).await?;
        let tasks: Vec<_> = fixture.tasks(written.case).into_iter().collect();
        let entry = Entries::entry(&loaded.graph, &tasks, 1);
        let clone = Git::clone_of(&written.root())?;
        edit.apply(&clone.path().join("clone"), fixture.count())?;
        let root = Git::clone_root(&clone)?;
        let options = written.shard_options();
        let ran = Shard::run(root, &entry, Arc::new(NoSetups), options);
        let ran = Box::pin(ran).await?;
        let package = edit.package(fixture.count());
        let drifts =
            edit.place() == Place::Input && fixture.reaches_a_task(package);
        assert_eq!(
            matches!(ran.parity, Parity::Mismatch { .. }),
            drifts,
            "{ran:?}"
        );
        assert_eq!(ran.exit == ShardExit::HashMismatch, drifts);
        Ok(())
    }

    /// One shard with every task of the workspace, run in a clone of it.
    async fn run_all(
        &self,
        written: &Written,
    ) -> Result<ShardOutcome, Failure> {
        let loaded = written.load(&written.root(), Walk::Shared).await?;
        let tasks: Vec<_> = self.tasks(written.case).into_iter().collect();
        let entry = Entries::entry(&loaded.graph, &tasks, 1);
        let clone = Git::clone_of(&written.root())?;
        let root = Git::clone_root(&clone)?;
        let ran = Shard::run(
            root,
            &entry,
            Arc::new(NoSetups),
            written.shard_options(),
        );
        Ok(Box::pin(ran).await?)
    }
}
