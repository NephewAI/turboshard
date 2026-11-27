//! Serves turbo's remote-cache mock on a port, for the GitHub test; never shipped.

use std::io::Write;
use std::process::ExitCode;

/// Why the server could not start.
#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    /// The port argument is missing or not a port.
    #[error("usage: turboshard-e2e-cache <port>")]
    Usage,
    /// The runtime or the mock failed.
    #[error("the cache mock failed: {0}")]
    Mock(Reason),
}

/// What the runtime or the mock said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason(pub String);

impl std::fmt::Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The mock cache server.
#[derive(Debug, Clone, Copy)]
pub struct Server;

impl Server {
    /// Serves the mock on the port in the first argument until killed.
    #[must_use]
    pub fn main() -> ExitCode {
        match Self::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                writeln!(std::io::stderr(), "{error}").ok();
                ExitCode::from(2)
            }
        }
    }

    /// Parses the port and runs the mock.
    fn serve() -> Result<(), ServerError> {
        let port: u16 = std::env::args()
            .nth(1)
            .and_then(|port| port.parse().ok())
            .ok_or(ServerError::Usage)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|error| ServerError::Mock(Reason(error.to_string())))?;
        runtime
            .block_on(turborepo_vercel_api_mock::start_test_server(port, None))
            .map_err(|error| ServerError::Mock(Reason(error.to_string())))
    }
}
