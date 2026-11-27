//! Why logging couldn't be set up.

use crate::exit::{Classified, Exit};

/// Reports or logging couldn't be set up.
#[derive(Debug, thiserror::Error)]
pub enum LoggingError {
    /// A subscriber was already set.
    #[error("a tracing subscriber is already installed")]
    Subscriber(#[from] tracing_subscriber::util::TryInitError),
    /// The error report hook was already set.
    #[error("an error report hook is already installed")]
    Reports(#[from] eyre::InstallError),
}

impl Classified for LoggingError {
    fn exit(&self) -> Exit {
        Exit::Other
    }
}
