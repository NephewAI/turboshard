//! The GitHub side of a hosted run: the cancel, and the failed list stored.

use std::collections::BTreeSet;

use httpmock::{Method, Mock};
use turboshard_plan::{MatrixEntry, TaskKey};

use super::checkout::Ran;
use super::hosted::Hosting;
use super::{Answer, CaseError, Checkout, Event, Need, Scenarios, ShardEnded};
use crate::commands::tests::support::mock::{MockCase, RuntimeBlock};
use crate::tests::support::CaptureBuffer;
use turboshard_plan::{RunAttempt, RunId};
use turboshard_turbo::TurboSettings;
use turboshard_turbo::cache::{FailedList, RemoteCache, RunKey};

/// The tasks a shard stored as failed, when it stored any.
pub(super) type Stored = Option<BTreeSet<TaskKey>>;

impl Hosting {
    /// The mock that answers the run's cancel.
    fn cancel(self, answer: Answer) -> Mock<'static> {
        let path = format!(
            "/repos/{}/actions/runs/{}/cancel",
            self.0.repository_name(),
            self.id()
        );
        MockCase::github_mock().mock(|when, then| {
            when.method(Method::POST).path(path);
            then.status(answer.status());
        })
    }

    /// The tasks the shard stored as failed, if it stored any, read back.
    pub(super) fn stored(
        self,
        checkout: &Checkout,
        entry: &MatrixEntry,
    ) -> Result<Stored, CaseError> {
        let key = RunKey {
            repository: self.0.repository_name(),
            run: RunId(self.id()),
            attempt: RunAttempt(1),
        };
        let settings = TurboSettings::from_pairs(self.0.turbo_team_values());
        let staging = checkout.root().join("read-back");
        std::fs::create_dir_all(&staging)?;
        let list = RuntimeBlock::run_case(async {
            let cache = RemoteCache::connect_remote_cache(&settings, staging)?;
            cache.read_failed(&key, &entry.name).await
        })??;
        let tasks = |FailedList(records): FailedList| {
            records.into_iter().map(|record| record.task).collect()
        };
        Ok(list.map(tasks))
    }
}

impl Hosting {
    /// Checks the run ended, cancelled and stored as the failures say.
    fn verify(
        ran: Ran,
        event: Event,
        failures: &BTreeSet<TaskKey>,
        cancel: &Mock<'_>,
    ) -> Result<(), CaseError> {
        let failed = !failures.is_empty();
        assert_eq!(ShardEnded::passed(ran)?, !failed);
        let cancelled = event == Event::Listed && failed;
        assert_eq!(cancel.calls(), usize::from(cancelled));
        Ok(())
    }
}

impl Scenarios<'_> {
    /// Runs on GitHub where the staging for the failed list can't be written.
    pub(crate) fn hosted_unstorable(
        &self,
        event: Event,
    ) -> Result<(), CaseError> {
        let repo = self.0.needing(|_| Need::Nothing);
        let hosting = Hosting(MockCase::open_mock_case());
        let written = repo.write(hosting.0)?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        let temp = checkout.root().with_file_name("runner-temp");
        std::fs::create_dir_all(temp.join(".turbo"))?;
        std::fs::write(temp.join(".turbo/turboshard"), "a file")?;
        let vars = hosting.variables(&checkout, event);
        let cancel = hosting.cancel(Answer::Accepted);
        let capture = CaptureBuffer::default();
        let subscriber = tracing_subscriber::fmt()
            .with_writer(capture.clone())
            .with_ansi(false)
            .finish();
        let ran = tracing::subscriber::with_default(subscriber, || {
            checkout.run_with(&written, &entry, vars)
        })?;
        let passed = ShardEnded::passed(ran)?;
        assert!(!passed);
        assert!(
            capture
                .written_text()
                .contains("couldn't store the failed list")
        );
        assert_eq!(cancel.calls(), usize::from(event == Event::Listed));
        Ok(())
    }

    /// Runs on GitHub with the failing scripts; a listed event cancels the run.
    pub(crate) fn hosted_step_variables(
        &self,
        event: Event,
        answer: Answer,
    ) -> Result<(), CaseError> {
        let repo = self.0.needing(|_| Need::Nothing);
        let hosting = Hosting(MockCase::open_mock_case());
        let written = repo.write(hosting.0)?;
        let entry = written.entry(&[])?;
        let checkout = Checkout::of(&written)?;
        let vars = hosting.variables(&checkout, event);
        let cancel = hosting.cancel(answer);
        let ran = checkout.run_with(&written, &entry, vars)?;
        let failures = repo.expected_failures(&written);
        let kept = Some(failures.clone()).filter(|tasks| !tasks.is_empty());
        Hosting::verify(ran, event, &failures, &cancel)?;
        assert_eq!(hosting.stored(&checkout, &entry)?, kept);
        Ok(())
    }
}
