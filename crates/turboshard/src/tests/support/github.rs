//! The mock GitHub a process shares, and a step's variables with more.

use std::sync::LazyLock;

use httpmock::MockServer;

use super::step_variables::GITHUB;

/// The process's one mock server, each case under an owner of its own.
pub(crate) static MOCK_SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// A GitHub step's variables, with `more` in place of any of them.
pub(crate) fn hosted_step_variables(
    more: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let base = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    base.chain(more).collect()
}
