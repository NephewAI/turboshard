//! The GitHub side of a hosted run: the cancel, and the failed list stored.

use std::collections::BTreeSet;

use httpmock::{Method, Mock};
use turboshard_plan::{MatrixEntry, TaskKey};

use super::checkout::Ran;
use super::hosted::Hosting;
use super::{Answer, CaseError, Checkout, Event, Exits, Need, Scenarios};
use crate::commands::tests::support::mock::{Block, Case};
use crate::environment::{Repository, RunAttempt, RunId};
use crate::exit::Exit;
use crate::turbo::TurboSettings;
use crate::turbo::cache::{FailedList, RemoteCache, RunKey, Staging};

/// The tasks a shard stored as failed, when it stored any.
pub(super) type Stored = Option<BTreeSet<TaskKey>>;

impl Hosting {
    /// The mock that answers the run's cancel.
    fn cancel(self, answer: Answer) -> Mock<'static> {
        let path = format!(
            "/repos/{}/actions/runs/{}/cancel",
            self.0.repository(),
            self.id()
        );
        Case::github().mock(|when, then| {
            when.method(Method::POST).path(path);
            then.status(answer.status());
        })
    }

    /// The tasks the shard stored as failed, if it stored any, read back.
    fn stored(
        self,
        checkout: &Checkout,
        entry: &MatrixEntry,
    ) -> Result<Stored, CaseError> {
        let key = RunKey {
            repository: Repository::from(self.0.repository()),
            run: RunId(self.id()),
            attempt: RunAttempt(1),
        };
        let settings = TurboSettings::from_pairs(self.0.turbo());
        let staging = Staging(checkout.root().join("read-back"));
        std::fs::create_dir_all(&staging.0)?;
        let list = Block::on(async {
            let cache = RemoteCache::connect(&settings, staging)?;
            cache.failed(&key, &entry.name).await
        })??;
        let tasks = |FailedList(records): FailedList| {
            records.into_iter().map(|record| record.task).collect()
        };
        Ok(list.map(tasks))
    }
}

impl Hosting {
    /// Checks the run exited, cancelled and stored as the failures say.
    fn verify(
        ran: Ran,
        event: Event,
        failures: &BTreeSet<TaskKey>,
        cancel: &Mock<'_>,
    ) -> Result<(), CaseError> {
        let failed = !failures.is_empty();
        let code = ran.map_err(|error| CaseError::Run(format!("{error:?}")))?;
        let wanted = if failed {
            Exit::TaskFailed
        } else {
            Exit::Success
        };
        assert!(Exits::is(code, wanted), "{code:?}");
        let cancelled = event == Event::Listed && failed;
        assert_eq!(cancel.calls(), usize::from(cancelled));
        Ok(())
    }
}

impl Scenarios<'_> {
    /// Runs on GitHub with the failing scripts; a listed event cancels the run.
    pub(crate) fn hosted(
        &self,
        event: Event,
        answer: Answer,
    ) -> Result<(), CaseError> {
        let repo = self.0.needing(|_| Need::Nothing);
        let hosting = Hosting(Case::open());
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
