//! The signal handler that stops a shard's tasks, from process signals.

use turborepo_signals::{SignalHandler, listeners::get_signal};

/// # Shard Signal Handler
///
/// The signal handler that a shard run uses to stop its tasks.
#[derive(derive_more::Debug)]
pub struct ShardSignals(#[debug(skip)] pub(crate) SignalHandler);

impl ShardSignals {
    /// # Listen For Signals
    ///
    /// Listens for the process's Ctrl-C and termination signals, and fails when
    /// the signal source cannot be set up.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::ShardSignals;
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
}
