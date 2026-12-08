//! Runs shards in clones to check reported failures, hash drift, signals and
//! undefined tasks.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::{MatrixEntry, TaskKey};

use super::matrix_entries::build_hashed_entry;
use super::no_setups::NoSetups;
use super::run_quietly;
use crate::TurboError;
use crate::lib_tests::helpers::FixtureWorkspace;
use crate::lib_tests::helpers::PlaceKind;
use crate::lib_tests::helpers::WorkspaceEdit;
use crate::lib_tests::helpers::WrittenWorkspace;
use crate::lib_tests::helpers::git_clone::GitClone;
use crate::lib_tests::helpers::test_failure::TestFailure;
use crate::shard::SummaryTask;
use crate::shard::{ShardExit, ShardOutcome, ShardSignals};

impl FixtureWorkspace {
    /// Runs every task as one shard and checks that exactly the expected tasks
    /// fail.
    pub(crate) async fn reports_failures(&self) -> Result<(), TestFailure> {
        let written = self.write_workspace()?;
        let (_, ran) = self
            .run_all(&written, &ShardSignals::with_in_process_signals())
            .await?;
        let failed: BTreeSet<_> =
            ran.failed.iter().map(|task| task.task_id.clone()).collect();
        let expected = self.expected_failures(written.case);
        assert_eq!(failed, expected);
        assert_eq!(ran.exit == ShardExit::Passed, expected.is_empty());
        let records = ran.failed_records();
        let said = |task: &SummaryTask| {
            task.execution.as_ref().and_then(|run| run.error.clone())
        };
        let errors = ran.failed.iter().map(said).map(Option::unwrap_or_default);
        assert!(errors.eq(records.iter().map(|record| record.error.clone())));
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
        let entry = build_hashed_entry(&loaded.graph, &tasks, 1);
        let clone = GitClone::clone_repository(&written.root_dir())?;
        let count = fixture.package_count();
        edit.apply_to_root(&clone.root_path(), count)?;
        let root = clone.turbo_root()?;
        let options = written.shard_options();
        let ran =
            run_quietly(root, &entry, Arc::new(NoSetups), options).await?;
        let package = edit.package_index(count);
        let drifts =
            edit.place == PlaceKind::Input && fixture.reaches_a_task(package);
        assert_eq!(ran.mismatch.is_some(), drifts, "{ran:?}");
        assert_eq!(ran.exit == ShardExit::HashMismatch, drifts);
        assert_eq!(ran.mismatch_error().is_some(), drifts);
        Ok(())
    }

    /// Runs one shard with every task of the workspace in a clone of it.
    pub(crate) async fn run_all(
        &self,
        written: &WrittenWorkspace,
        signals: &ShardSignals,
    ) -> Result<(MatrixEntry, ShardOutcome), TestFailure> {
        let loaded = written.load_shared_graph().await?;
        let tasks: Vec<_> = self.list_tasks(written.case).into_iter().collect();
        let entry = build_hashed_entry(&loaded.graph, &tasks, 1);
        let ran = written.run_in_clone(&entry, signals).await?;
        Ok((entry, ran))
    }
    /// Notifies the signal handler before the run, so that the run is
    /// interrupted.
    pub(crate) async fn run_interrupted(&self) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let signals = ShardSignals::with_in_process_signals();
        signals.0.notify_signal();
        signals.0.signal_started().await;
        let (_entry, ran) = fixture.run_all(&written, &signals).await?;
        assert_eq!(ran.exit, ShardExit::Interrupted, "{ran:?}");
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
        let entry = build_hashed_entry(&loaded.graph, &[undefined], 1);
        let signals = ShardSignals::with_in_process_signals();
        let ran = written.run_in_clone(&entry, &signals).await;
        let refused =
            matches!(ran, Err(TestFailure::Turbo(TurboError::TurboRun(_))));
        assert!(refused, "{ran:?}");
        Ok(())
    }
}
