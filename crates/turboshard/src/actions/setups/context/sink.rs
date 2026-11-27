//! Where a setup's log lines go.

use std::fmt;
use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

/// Where a setup's group of log lines goes, whole, so groups never interleave.
#[derive(Clone)]
pub struct Sink(Arc<Mutex<Writer>>);

/// Anything logs can be written to.
type Writer = Box<dyn Write + Send>;

impl fmt::Debug for Sink {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Sink")
    }
}

impl Sink {
    /// Writes to stdout, where the runner reads workflow commands.
    #[must_use]
    pub fn stdout() -> Self {
        Self::to(io::stdout())
    }

    /// Writes to any writer, such as `protocol::Capture`.
    pub fn to(writer: impl Write + Send + 'static) -> Self {
        Self(Arc::new(Mutex::new(Box::new(writer))))
    }

    /// Writes the text as one piece.
    pub(in super::super) fn put(&self, text: &str) {
        let mut writer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        writer.write_all(text.as_bytes()).ok();
        writer.flush().ok();
    }
}
