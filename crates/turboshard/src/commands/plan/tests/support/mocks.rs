//! The process's one GitHub mock.

use std::sync::LazyLock;

use httpmock::MockServer;

/// The one GitHub mock of the process, each case under its own owner.
pub(super) static GITHUB: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);
