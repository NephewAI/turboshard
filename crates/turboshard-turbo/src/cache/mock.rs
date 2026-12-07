//! A mock turbo remote cache server that tests share, with one instance per
//! process.

use std::sync::LazyLock;

/// The one mock server that every caller in the process shares.
static SHARED: LazyLock<CacheMock> = LazyLock::new(CacheMock::start_server);

/// # Mock Remote Cache Server
///
/// A turbo remote cache API served from this process on a local port, for
/// tests.
#[derive(Debug)]
pub struct CacheMock {
    /// The local TCP port the server listens on.
    port: u16,
}

impl CacheMock {
    /// # Shared Mock Instance
    ///
    /// Returns the mock server of this process, starting it on first use.
    #[must_use]
    pub fn shared_instance() -> &'static Self {
        &SHARED
    }

    /// # Mock API URL
    ///
    /// Returns the `TURBO_API` value that reaches the mock server.
    #[must_use]
    pub fn api_url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Starts the server on its own thread and runtime, and waits until it
    /// listens.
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
