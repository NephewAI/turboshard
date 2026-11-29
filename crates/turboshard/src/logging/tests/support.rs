//! Shared by the logging and exit properties.

use crate::logging::LoggingSetup;
use crate::tests::support::CaptureBuffer;

/// What stderr and stdout got while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedOutput {
    /// What the formatter wrote.
    pub stderr: String,
    /// What the annotation layer wrote.
    pub out: String,
}

impl CapturedOutput {
    /// Runs `raise` under `logging`'s subscriber and returns what it wrote.
    pub fn run_under_subscriber(
        logging: &LoggingSetup,
        raise: impl FnOnce(),
    ) -> Self {
        let (stderr, out) =
            (CaptureBuffer::default(), CaptureBuffer::default());
        let subscriber = logging.build_subscriber(stderr.clone(), out.clone());
        tracing::subscriber::with_default(subscriber, raise);
        Self {
            stderr: stderr.written_text(),
            out: out.written_text(),
        }
    }
}
