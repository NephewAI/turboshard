//! The one turbo cache mock and one GitHub mock that every test case in the
//! process shares.

use crate::lib_tests::helpers::{MOCK_SERVER, open_case_number};
use httpmock::MockServer;
use turboshard_turbo::CacheMock;

/// A case that shares the mocks with the other cases, under a number of its
/// own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MockCase(pub(crate) usize);

impl MockCase {
    /// Opens the next case.
    pub(crate) fn open_mock_case() -> Self {
        Self(open_case_number())
    }

    /// Gives the cache team of this case.
    pub(crate) fn team_id(self) -> String {
        format!("team_case_{}", self.0)
    }

    /// Gives the `TURBO_*` values that make the cache mock treat the request as
    /// this case's team.
    pub(crate) fn turbo_team_values(self) -> Vec<(String, String)> {
        let vars = [
            ("TURBO_API", CacheMock::shared_instance().api_url()),
            ("TURBO_TEAMID", self.team_id()),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (String::from(name), value))
            .collect()
    }

    /// Gives the name of package `at` in this case's workspace.
    pub(crate) fn package_name(self, at: usize) -> String {
        format!("c{}-p{at}", self.0)
    }

    /// Gives the repository of this case's runs, under an owner of its own.
    pub(crate) fn repository_name(self) -> String {
        format!("owner-{}/r", self.0)
    }

    /// Gives the GitHub mock.
    pub(crate) fn github_mock() -> &'static MockServer {
        &MOCK_SERVER
    }
}
