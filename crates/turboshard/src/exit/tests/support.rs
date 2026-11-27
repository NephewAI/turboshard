//! Shared by the exit properties.

use std::io::{self, Write};
use std::sync::{Arc, Mutex, PoisonError};

use crate::environment::{Host, LogLevel};
use crate::exit::emission::Emission;
use crate::exit::{Failure, Logs};
use crate::logging::Logging;

/// A writer whose clones share one buffer.
#[derive(Debug, Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

/// A failure's annotation, raised on a throwaway subscriber.
pub struct Annotated;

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

impl Annotated {
    /// What the annotation layer wrote for the failure.
    pub fn text(failure: &Failure) -> String {
        let annotations = Capture::default();
        let logging = Logging::with(LogLevel::Warn, Host::Github);
        let subscriber = logging.subscriber(io::sink, annotations.clone());
        tracing::subscriber::with_default(subscriber, || {
            Emission::new(failure, Logs::Installed).annotate();
        });
        let buffer =
            annotations.0.lock().unwrap_or_else(PoisonError::into_inner);
        String::from_utf8_lossy(&buffer).into_owned()
    }
}
