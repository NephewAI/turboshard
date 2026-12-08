//! Test code for the GitHub side of a hosted run: the cancel request and the
//! stored failed list.

use std::collections::BTreeSet;

use httpmock::{Method, Mock};
use turboshard_plan::{MatrixEntry, TaskKey};

use super::checkout::RunOutcome;
use super::hosted::GitHubRun;
use super::{
    CancelAnswer, CaseError, RunEvent, RunScenarios, TaskNeed, WorkspaceClone,
    has_shard_passed,
};
use crate::commands::commands_tests::command_cases::mock::{
    MockCase, run_case_on_runtime,
};
use crate::lib_tests::shared_mocks::CaptureBuffer;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::TurboSettings;
use turboshard_turbo::{FailedRecord, RemoteCache, RunKey};

/// The tasks that a shard stored as failed, when it stored any.
pub(super) type StoredFailures = Option<BTreeSet<TaskKey>>;

impl GitHubRun {
    /// The mock that answers the cancel request of the run.
    fn cancel_mock(self, answer: CancelAnswer) -> Mock<'static> {
        let path = format!(
            "/repos/{}/actions/runs/{}/cancel",
            self.0.repository_name(),
            self.run_number()
        );
        MockCase::github_mock().mock(|when, then| {
            when.method(Method::POST).path(path);
            then.status(answer.http_status());
        })
    }

    /// Reads back the tasks that the shard stored as failed, if it stored any.
    pub(super) fn read_stored_failures(
        self,
        checkout: &WorkspaceClone,
        entry: &MatrixEntry,
    ) -> Result<StoredFailures, CaseError> {
        let key = RunKey {
            repository: self.0.repository_name(),
            run: RunId(self.run_number()),
            attempt: RunAttempt(1),
        };
        let settings: TurboSettings =
            self.0.turbo_team_values().into_iter().collect();
        let staging = checkout.clone_root().join("read-back");
        std::fs::create_dir_all(&staging)?;
        let list = run_case_on_runtime(async {
            let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
            cache.read_failed(&key, &entry.name).await
        })??;
        let tasks = |records: Vec<FailedRecord>| {
            records.into_iter().map(|record| record.task).collect()
        };
        Ok(list.map(tasks))
    }
}

impl GitHubRun {
    /// Checks that the run ended, was cancelled and stored its failures as the
    /// case says.
    fn verify_run_ended(
        ran: RunOutcome,
        event: RunEvent,
        failures: &BTreeSet<TaskKey>,
        cancel: &Mock<'_>,
    ) -> Result<(), CaseError> {
        let failed = !failures.is_empty();
        assert_eq!(has_shard_passed(ran)?, !failed);
        let cancelled = event == RunEvent::Listed && failed;
        assert_eq!(cancel.calls(), usize::from(cancelled));
        Ok(())
    }
}

impl RunScenarios<'_> {
    /// Runs on GitHub where the staging directory for the failed list cannot be
    /// written.
    pub(crate) fn run_hosted_unstorable(
        &self,
        event: RunEvent,
    ) -> Result<(), CaseError> {
        let repo = self.0.with_needs(|_| TaskNeed::Nothing);
        let hosting = GitHubRun(MockCase::open_mock_case());
        let written = repo.write_workspace(hosting.0)?;
        let entry = written.shard_entry(&[])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        let temp = checkout.clone_root().with_file_name("runner-temp");
        std::fs::create_dir_all(temp.join(".turbo"))?;
        std::fs::write(temp.join(".turbo/turboshard"), "a file")?;
        let vars = hosting.runner_variables(&checkout, event);
        let cancel = hosting.cancel_mock(CancelAnswer::Accepted);
        let capture = CaptureBuffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(capture.clone())
            .with_ansi(false)
            .finish();
        let ran = tracing::subscriber::with_default(subscriber, || {
            checkout.run_entry_with(&written, &entry, vars)
        })?;
        let passed = has_shard_passed(ran)?;
        assert!(!passed);
        assert!(
            capture
                .written_text()
                .contains("couldn't store the failed list")
        );
        assert_eq!(cancel.calls(), usize::from(event == RunEvent::Listed));
        Ok(())
    }

    /// Runs on GitHub with the failing scripts, and a listed event cancels the
    /// run.
    pub(crate) fn run_hosted(
        &self,
        event: RunEvent,
        answer: CancelAnswer,
    ) -> Result<(), CaseError> {
        let repo = self.0.with_needs(|_| TaskNeed::Nothing);
        let hosting = GitHubRun(MockCase::open_mock_case());
        let written = repo.write_workspace(hosting.0)?;
        let entry = written.shard_entry(&[])?;
        let checkout = WorkspaceClone::from_written(&written)?;
        let vars = hosting.runner_variables(&checkout, event);
        let cancel = hosting.cancel_mock(answer);
        let ran = checkout.run_entry_with(&written, &entry, vars)?;
        let failures = repo.expected_failures(&written, false);
        let kept = Some(failures.clone()).filter(|tasks| !tasks.is_empty());
        GitHubRun::verify_run_ended(ran, event, &failures, &cancel)?;
        assert_eq!(hosting.read_stored_failures(&checkout, &entry)?, kept);
        Ok(())
    }
}
