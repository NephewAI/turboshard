//! Serves a mock of turbo's remote cache for the GitHub test.

use std::fmt::Display;
use std::io::Write;
use std::process::ExitCode;
use std::str::FromStr;

use tokio::sync::oneshot::Sender;

#[cfg(test)]
mod tests;

/// Why the mock stopped.
#[derive(Debug, thiserror::Error)]
#[error("the cache mock failed: {0}")]
pub struct ServerError(pub Reason);

/// What the mock said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reason(pub String);

impl Display for Reason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// The TCP port the mock listens on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(pub u16);

impl FromStr for Port {
    type Err = std::num::ParseIntError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        text.parse().map(Self)
    }
}

/// The mock cache server.
#[derive(Debug, Clone, Copy)]
pub struct Server {
    /// Where it listens.
    pub port: Port,
}

impl Server {
    /// A server for `port`.
    #[must_use]
    pub const fn on(port: Port) -> Self {
        Self { port }
    }

    /// Serves until killed, and reports why it stopped.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::net::TcpListener;
    /// use std::process::ExitCode;
    /// use turboshard_e2e_cache::{Port, Server};
    ///
    /// # fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let taken = TcpListener::bind("0.0.0.0:0")?;
    /// let port = Port(taken.local_addr()?.port());
    /// let runtime = tokio::runtime::Runtime::new()?;
    /// let code = runtime.block_on(Server::on(port).main());
    /// assert_ne!(format!("{code:?}"), format!("{:?}", ExitCode::SUCCESS));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn main(self) -> ExitCode {
        self.serve(None)
            .await
            .err()
            .map_or(ExitCode::SUCCESS, |error| {
                writeln!(std::io::stderr(), "{error}").ok();
                ExitCode::from(2)
            })
    }

    /// Runs the mock, signalling `ready` once it listens.
    pub async fn serve(
        self,
        ready: Option<Sender<()>>,
    ) -> Result<(), ServerError> {
        turborepo_vercel_api_mock::start_test_server(self.port.0, ready)
            .await
            .map_err(|error| ServerError(Reason(error.to_string())))
    }
}
