//! The process's one turbo cache mock and one GitHub mock.

use std::future::Future;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use httpmock::MockServer;

use crate::environment::{VarName, VarValue};

/// The port of the process's one cache mock.
static CACHE_PORT: LazyLock<u16> = LazyLock::new(start_cache);

/// The process's one GitHub mock.
static GITHUB: LazyLock<MockServer> = LazyLock::new(MockServer::start);

/// How many cases have opened.
static OPENED: AtomicUsize = AtomicUsize::new(0);

/// Starts the cache mock on its own thread, and waits until it listens.
fn start_cache() -> u16 {
    let port = turborepo_vercel_api_mock::request_open_port().unwrap_or(0);
    let (ready, listening) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let Ok(runtime) = tokio::runtime::Runtime::new() else {
            return;
        };
        let (up, up_rx) = tokio::sync::oneshot::channel();
        runtime.spawn(turborepo_vercel_api_mock::start_test_server(
            port,
            Some(up),
        ));
        runtime.block_on(async {
            up_rx.await.ok();
            ready.send(()).ok();
            std::future::pending::<()>().await;
        });
    });
    listening.recv().ok();
    port
}

/// A case that shares the mocks with the others, under a number of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Case(pub(crate) usize);

impl Case {
    /// The next case.
    pub(crate) fn open() -> Self {
        Self(OPENED.fetch_add(1, Ordering::Relaxed))
    }

    /// The `TURBO_*` values that reach the cache mock as this case's team.
    pub(crate) fn turbo(self) -> Vec<(VarName, VarValue)> {
        let vars = [
            ("TURBO_API", format!("http://127.0.0.1:{}", *CACHE_PORT)),
            ("TURBO_TEAMID", format!("team_case_{}", self.0)),
            ("TURBO_TOKEN", "expected_token".to_owned()),
        ];
        vars.into_iter()
            .map(|(name, value)| (VarName::from(name), VarValue::from(value)))
            .collect()
    }

    /// The repository of this case's runs, under an owner of its own.
    pub(crate) fn repository(self) -> String {
        format!("owner-{}/r", self.0)
    }

    /// The GitHub mock.
    pub(crate) fn github() -> &'static MockServer {
        &GITHUB
    }
}

/// Runs async cases from a sync bolero property.
pub(crate) struct Block;

impl Block {
    /// Drives `case` on a runtime of its own.
    pub(crate) fn on<Case: Future>(
        case: Case,
    ) -> Result<Case::Output, std::io::Error> {
        Ok(tokio::runtime::Runtime::new()?.block_on(case))
    }
}
