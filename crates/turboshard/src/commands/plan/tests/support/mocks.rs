//! The process's two mock servers.

use std::sync::LazyLock;

use httpmock::MockServer;

/// The port of the process's one remote-cache mock.
pub(super) static TURBO_PORT: LazyLock<u16> = LazyLock::new(start_turbo);

/// The one GitHub mock of the process, each case under its own owner.
pub(super) static GITHUB: LazyLock<MockServer> =
    LazyLock::new(MockServer::start);

/// Starts the cache mock on its own thread, and waits until it listens.
fn start_turbo() -> u16 {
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
