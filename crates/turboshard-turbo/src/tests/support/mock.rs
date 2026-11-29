use std::sync::LazyLock;

/// The process's one mock of the Vercel API that serves the remote cache.
pub(super) struct VercelApiMock;

/// The port of the mock.
static PORT: LazyLock<u16> = LazyLock::new(VercelApiMock::start_mock_server);

impl VercelApiMock {
    /// The port the mock listens on.
    pub(super) fn listen_port() -> u16 {
        *PORT
    }

    /// Starts the mock on its own thread and runtime, and waits for it.
    fn start_mock_server() -> u16 {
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
}
