//! The process's one remote-cache mock server, for tests of turbo's cache.

use std::sync::LazyLock;

/// The mock every caller in the process shares.
static SHARED: LazyLock<CacheMock> = LazyLock::new(CacheMock::start_server);

/// Turbo's remote cache, served from this process.
#[derive(Debug)]
pub struct CacheMock {
    /// The port it listens on.
    port: u16,
}

impl CacheMock {
    /// The mock of this process, started on first use.
    #[must_use]
    pub fn shared_instance() -> &'static Self {
        &SHARED
    }

    /// The `TURBO_API` value that reaches the mock.
    #[must_use]
    pub fn api_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Starts the server on its own thread and runtime, and waits for it.
    fn start_server() -> Self {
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
                    runtime.block_on(
                        turborepo_vercel_api_mock::start_test_server(
                            port,
                            Some(up),
                        ),
                    )
                })
                .ok();
        });
        listening.recv().ok();
        Self { port }
    }
}
