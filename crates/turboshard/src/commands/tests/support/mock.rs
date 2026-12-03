//! The process's one turbo cache mock and one GitHub mock.

use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::tests::support::MOCK_SERVER;
use httpmock::MockServer;
use turboshard_turbo::mock::CacheMock;

/// How many cases have opened.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// A case that shares the mocks with the others, under a number of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MockCase(pub(crate) usize);

impl MockCase {
    /// The next case.
    pub(crate) fn open_mock_case() -> Self {
        Self(OPENED.fetch_add(1, Ordering::Relaxed))
    }

    /// The `TURBO_*` values that reach the cache mock as this case's team.
    pub(crate) fn turbo_team_values(self) -> Vec<(String, String)> {
        let vars = [
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", format!("team_case_{}", self.0)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// The repository of this case's runs, under an owner of its own.
    pub(crate) fn repository_name(self) -> String {
        format!("owner-{}/r", self.0)
    }

    /// The GitHub mock.
    pub(crate) fn github_mock() -> &'static MockServer {
        &MOCK_SERVER
    }
}

/// Runs async cases from a sync bolero property.
pub(crate) struct RuntimeBlock;

impl RuntimeBlock {
    /// Drives `case` on a runtime of its own.
    pub(crate) fn run_case<Case: Future>(
        case: Case,
    ) -> Result<Case::Output, std::io::Error> {
        Ok(tokio::runtime::Runtime::new()?.block_on(case))
    }
}
