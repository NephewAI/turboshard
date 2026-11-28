//! What an action annotates on GitHub.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use crate::environment::{Host, LogLevel};
use crate::logging::Logging;

/// A writer whose clones share one buffer.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The workflow commands that `emit` raises on GitHub.
pub(crate) struct Annotated;

impl Annotated {
    /// The annotation lines `emit` writes.
    pub(crate) fn by(emit: impl FnOnce()) -> String {
        let seen = Shared::default();
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let subscriber = logging.subscriber(io::sink, seen.clone());
        tracing::subscriber::with_default(subscriber, emit);
        let buffer = seen.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}
