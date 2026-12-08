//! Shared by the logging and exit properties.

use crate::lib_tests::helpers::shared_mocks::{CaptureBuffer, StoppedBlocks};
use crate::logging::LoggingSetup;

/// What the single output stream held while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedOutput {
    /// What the formatter wrote, which is the lines inside stopped blocks.
    pub stderr: String,
    /// What the annotation layer wrote, which is the lines outside stopped
    /// blocks.
    pub out: String,
    /// The stream as written, with the stop markers included.
    pub stream: String,
}

impl CapturedOutput {
    /// Runs `raise` under the subscriber of `logging` and returns what the
    /// stream held.
    pub fn run_under_subscriber(
        logging: &LoggingSetup,
        raise: impl FnOnce(),
    ) -> Self {
        let stream = CaptureBuffer::default();
        let subscriber = logging.build_subscriber(stream.clone());
        tracing::subscriber::with_default(subscriber, raise);
        let written = stream.written_text();
        let split = StoppedBlocks::split_stop_blocks(&written);
        Self {
            stderr: StoppedBlocks::join_lines(&split.inside),
            out: StoppedBlocks::join_lines(&split.outside),
            stream: written.clone(),
        }
    }
}
