//! The process's signals, which stop a shard's tasks.

use turborepo_signals::{SignalHandler, listeners::get_signal};

/// The signal handler a shard run stops its tasks with.
#[derive(derive_more::Debug)]
pub struct ShardSignals(#[debug(skip)] pub(crate) SignalHandler);

impl ShardSignals {
    /// Listens for the process's Ctrl-C and termination signals.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::shard::ShardSignals;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() {
    /// assert!(ShardSignals::listen_for_signals().is_ok());
    /// # }
    /// ```
    pub fn listen_for_signals() -> std::io::Result<Self> {
        let source = get_signal().map_err(std::io::Error::other)?;
        Ok(Self(SignalHandler::new(source)))
    }

    /// A handler that fires only when notified in process.
    #[must_use]
    pub fn with_in_process_signals() -> Self {
        Self(SignalHandler::new(futures::stream::pending()))
    }
}
