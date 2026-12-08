//! The mock GitHub a process shares, and a step's variables with more.

use std::sync::LazyLock;

use httpmock::MockServer;

use super::step_variables::GITHUB;

/// The mock server that the whole process shares, where each case runs under an
/// owner of its own.
pub(crate) static MOCK_SERVER: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// The variables of a GitHub step, where any entry of `more` replaces the
/// variable of the same name.
pub(crate) fn hosted_step_variables(
    more: impl IntoIterator<Item = (String, String)>,
) -> Vec<(String, String)> {
    let base = GITHUB
        .iter()
        .map(|(name, value)| (String::from(*name), String::from(*value)));
    base.chain(more).collect()
}
