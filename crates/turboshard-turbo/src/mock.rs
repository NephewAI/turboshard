//! The process's one remote-cache mock server, for tests of turbo's cache.

use std::sync::LazyLock;

/// The port of the mock.
static PORT: LazyLock<u16> = LazyLock::new(start_mock);

/// Starts the mock on its own thread and runtime, and waits for it.
fn start_mock() -> u16 {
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

/// Turbo's remote cache, served from this process.
#[derive(Debug, Clone, Copy)]
pub struct CacheMock;

impl CacheMock {
    /// The `TURBO_API` value that reaches the mock.
    #[must_use]
    pub fn api_url() -> String {
        format!("http://127.0.0.1:{}", *PORT)
    }
}
