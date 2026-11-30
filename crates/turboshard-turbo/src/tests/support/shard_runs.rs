//! Shard runs: reported failures, caught drift, signals and undefined tasks.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::{MatrixEntry, TaskKey};

use super::edit::WorkspaceEdit;
use super::entries::MatrixEntries;
use super::failure::TestFailure;
use super::git::GitFixture;
use super::no_setups::NoSetups;
use super::place::PlaceKind;
use super::quiet_run;
use super::workspace::FixtureWorkspace;
use super::written::WrittenWorkspace;
use crate::shard::{
    HashParity, ShardError, ShardExit, ShardOutcome, ShardRunner, ShardSignals,
};

impl FixtureWorkspace {
    /// Runs every task as one shard; exactly the expected tasks fail.
    pub(crate) async fn reports_failures(&self) -> Result<(), TestFailure> {
        let written = self.write_workspace()?;
        let (entry, ran) = self
            .run_all(&written, &ShardSignals::with_in_process_signals())
            .await?;
        let failed: BTreeSet<_> =
            ran.failed.iter().map(|task| task.task_id.clone()).collect();
        let expected = self.expected_failures(written.case);
        assert_eq!(failed, expected);
        assert_eq!(ran.exit == ShardExit::Passed, expected.is_empty());
        let records = ran.failed_records(&entry).0;
        assert!(records.iter().all(|record| record.shard == entry.name));
        ran.assert_records_say_why(&records);
        let recorded: BTreeSet<_> =
            records.into_iter().map(|record| record.task).collect();
        assert_eq!(recorded, expected);
        Ok(())
    }

    /// Plans every task, edits a clone, and runs the shard there.
    pub(crate) async fn run_on_edited_clone(
        &self,
        edit: WorkspaceEdit,
    ) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let loaded = written.load_shared_graph().await?;
        let tasks: Vec<_> =
            fixture.list_tasks(written.case).into_iter().collect();
        let entry = MatrixEntries::build_entry(&loaded.graph, &tasks, 1);
        let clone = GitFixture::clone_of(&written.root_dir())?;
        let count = fixture.package_count();
        edit.apply_to_root(&clone.path().join("clone"), count)?;
        let root = GitFixture::clone_root(&clone)?;
        let options = written.shard_options();
        let ran = quiet_run(root, &entry, Arc::new(NoSetups), options).await?;
        let package = edit.package_index(count);
        let drifts = edit.place_kind() == PlaceKind::Input
            && fixture.reaches_a_task(package);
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
        written: &WrittenWorkspace,
        signals: &ShardSignals,
    ) -> Result<(MatrixEntry, ShardOutcome), TestFailure> {
        let loaded = written.load_shared_graph().await?;
        let tasks: Vec<_> = self.list_tasks(written.case).into_iter().collect();
        let entry = MatrixEntries::build_entry(&loaded.graph, &tasks, 1);
        let clone = GitFixture::clone_of(&written.root_dir())?;
        let root = GitFixture::clone_root(&clone)?;
        let ran = Box::pin(ShardRunner::run_shard_tasks(
            root,
            &entry,
            Arc::new(NoSetups),
            written.shard_options(),
            signals,
        ))
        .await?;
        Ok((entry, ran))
    }
    /// Notifies the handler before the run, so the run is interrupted.
    pub(crate) async fn run_interrupted(&self) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let signals = ShardSignals::with_in_process_signals();
        signals.0.notify_signal();
        signals.0.signal_started().await;
        let (_entry, ran) = fixture.run_all(&written, &signals).await?;
        assert_eq!(ran.exit, ShardExit::Interrupted, "{ran:?}");
        assert!(format!("{signals:?}").starts_with("ShardSignals"));
        Ok(())
    }

    /// Runs a shard whose only task no package defines, which fails to run.
    pub(crate) async fn names_an_undefined_task(
        &self,
    ) -> Result<(), TestFailure> {
        let written = self.write_workspace()?;
        let loaded = written.load_shared_graph().await?;
        let names = self.collect_package_names(written.case);
        let undefined = TaskKey {
            package: names.first().cloned().unwrap_or_default().into(),
            task: "undefined".into(),
        };
        let entry = MatrixEntries::build_entry(&loaded.graph, &[undefined], 1);
        let clone = GitFixture::clone_of(&written.root_dir())?;
        let root = GitFixture::clone_root(&clone)?;
        let signals = ShardSignals::with_in_process_signals();
        let ran = Box::pin(ShardRunner::run_shard_tasks(
            root,
            &entry,
            Arc::new(NoSetups),
            written.shard_options(),
            &signals,
        ))
        .await;
        assert!(matches!(ran, Err(ShardError::Run(_))), "{ran:?}");
        Ok(())
    }
}
