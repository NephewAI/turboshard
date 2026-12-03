//! Shared by the logging and exit properties.

use crate::logging::LoggingSetup;
use crate::tests::support::{CaptureBuffer, StoppedBlocks};

/// What the one stream held while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedOutput {
    /// What the formatter wrote: the lines inside stopped blocks.
    pub stderr: String,
    /// What the annotation layer wrote: the lines outside stopped blocks.
    pub out: String,
    /// The stream as written, stop markers included.
    pub stream: String,
}

impl CapturedOutput {
    /// Runs `raise` under `logging`'s subscriber and returns what it wrote.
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
