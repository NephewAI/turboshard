//! The process's one remote-cache mock server, for tests of turbo's cache.

use std::sync::LazyLock;

/// The port of the mock.
static PORT: LazyLock<u16> = LazyLock::new(start_mock);

/// Starts the mock on its own thread and runtime, and waits for it.
fn start_mock() -> u16 {
    let port = turborepo_vercel_api_mock::request_open_port().unwrap_or(0);
    let (ready, listening) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        tokio::runtime::Runtime::new()
            .map(|runtime| {
                let (up, up_rx) = tokio::sync::oneshot::channel();
                runtime.spawn(async move {
                    up_rx.await.ok();
                    ready.send(()).ok();
                });
                runtime.block_on(turborepo_vercel_api_mock::start_test_server(
                    port,
                    Some(up),
                ))
            })
            .ok();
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
