//! Shared by the logging and exit properties.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use tracing_subscriber::fmt::MakeWriter;

use crate::logging::Logging;

/// An in-memory writer whose clones share one buffer, to read back what was written.
#[derive(Debug, Clone, Default)]
pub struct Capture(Arc<Mutex<Vec<u8>>>);

/// What stderr and stdout got while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    /// What the formatter wrote.
    pub stderr: String,
    /// What the annotation layer wrote.
    pub out: String,
}

impl Write for Capture {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        buffer.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Capture {
    type Writer = Self;

    fn make_writer(&'a self) -> Self {
        self.clone()
    }
}

impl Capture {
    /// Everything written so far, as text.
    pub fn contents(&self) -> String {
        let buffer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}

impl Captured {
    /// Runs `raise` under a subscriber made by `logging`, and returns what it wrote.
    pub fn run(logging: &Logging, raise: impl FnOnce()) -> Self {
        let (stderr, out) = (Capture::default(), Capture::default());
        let subscriber = logging.subscriber(stderr.clone(), out.clone());
        tracing::subscriber::with_default(subscriber, raise);
        Self {
            stderr: stderr.contents(),
            out: out.contents(),
        }
    }
}
