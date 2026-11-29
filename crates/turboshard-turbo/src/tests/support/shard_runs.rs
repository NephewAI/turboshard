//! Shard runs: reported failures, caught drift, signals and undefined tasks.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::{MatrixEntry, TaskKey};

use super::edit::Edit;
use super::entries::Entries;
use super::failure::Failure;
use super::git::Git;
use super::no_setups::NoSetups;
use super::place::Place;
use super::quiet_run;
use super::workspace::FixtureWorkspace;
use super::written::Written;
use crate::graph::GraphWalk;
use crate::shard::{
    HashParity, ShardError, ShardExit, ShardOutcome, ShardRunner, ShardSignals,
};

impl FixtureWorkspace {
    /// Runs every task as one shard; exactly the expected tasks fail.
    pub(crate) async fn reports_failures(&self) -> Result<(), Failure> {
        let written = self.write()?;
        let (entry, ran) = self
            .run_all(&written, &ShardSignals::with_no_signals())
            .await?;
        let failed: BTreeSet<_> =
            ran.failed.iter().map(|task| task.task_id.clone()).collect();
        let expected = self.expected_failures(written.case);
        assert_eq!(failed, expected);
        assert_eq!(ran.exit == ShardExit::Passed, expected.is_empty());
        let records = ran.failed_records(&entry).0;
        assert!(records.iter().all(|record| record.shard == entry.name));
        let recorded: BTreeSet<_> =
            records.into_iter().map(|record| record.task).collect();
        assert_eq!(recorded, expected);
        Ok(())
    }

    /// Plans every task, edits a clone, and runs the shard there.
    pub(crate) async fn drifts(&self, edit: Edit) -> Result<(), Failure> {
        let fixture = self.passing();
        let written = fixture.write()?;
        let loaded = written.load(&written.root(), GraphWalk::Shared).await?;
        let tasks: Vec<_> = fixture.tasks(written.case).into_iter().collect();
        let entry = Entries::entry(&loaded.graph, &tasks, 1);
        let clone = Git::clone_of(&written.root())?;
        edit.apply(&clone.path().join("clone"), fixture.count())?;
        let root = Git::clone_root(&clone)?;
        let options = written.shard_options();
        let ran = quiet_run(root, &entry, Arc::new(NoSetups), options).await?;
        let package = edit.package(fixture.count());
        let drifts =
            edit.place() == Place::Input && fixture.reaches_a_task(package);
        assert_eq!(
            matches!(ran.parity, HashParity::Mismatch { .. }),
            drifts,
            "{ran:?}"
        );
        assert_eq!(ran.exit == ShardExit::HashMismatch, drifts);
        assert_eq!(ran.mismatch_error().is_some(), drifts);
        Ok(())
    }

    /// One shard with every task of the workspace, run in a clone of it.
    pub(crate) async fn run_all(
        &self,
        written: &Written,
        signals: &ShardSignals,
    ) -> Result<(MatrixEntry, ShardOutcome), Failure> {
        let loaded = written.load(&written.root(), GraphWalk::Shared).await?;
        let tasks: Vec<_> = self.tasks(written.case).into_iter().collect();
        let entry = Entries::entry(&loaded.graph, &tasks, 1);
        let clone = Git::clone_of(&written.root())?;
        let root = Git::clone_root(&clone)?;
        let ran = ShardRunner::run(
            root,
            &entry,
            Arc::new(NoSetups),
            written.shard_options(),
            signals,
        );
        let ran = Box::pin(ran).await?;
        Ok((entry, ran))
    }
    /// Notifies the handler before the run, so the run is interrupted.
    pub(crate) async fn interrupted(&self) -> Result<(), Failure> {
        let fixture = self.passing();
        let written = fixture.write()?;
        let signals = ShardSignals::with_no_signals();
        signals.0.notify_signal();
        signals.0.signal_started().await;
        let (_entry, ran) = fixture.run_all(&written, &signals).await?;
        assert_eq!(ran.exit, ShardExit::Interrupted, "{ran:?}");
        assert!(format!("{signals:?}").starts_with("ShardSignals"));
        Ok(())
    }

    /// Runs a shard whose only task no package defines, which fails to run.
    pub(crate) async fn names_an_undefined_task(&self) -> Result<(), Failure> {
        let written = self.write()?;
        let loaded = written.load(&written.root(), GraphWalk::Shared).await?;
        let names = self.names(written.case);
        let undefined = TaskKey {
            package: names.first().cloned().unwrap_or_default().into(),
            task: "undefined".into(),
        };
        let entry = Entries::entry(&loaded.graph, &[undefined], 1);
        let clone = Git::clone_of(&written.root())?;
        let root = Git::clone_root(&clone)?;
        let signals = ShardSignals::with_no_signals();
        let ran = ShardRunner::run(
            root,
            &entry,
            Arc::new(NoSetups),
            written.shard_options(),
            &signals,
        );
        let ran = Box::pin(ran).await;
        assert!(matches!(ran, Err(ShardError::Run(_))), "{ran:?}");
        Ok(())
    }
}
