//! The helpers that the tests of this module share.

use crate::lib_tests::helpers::{CaptureBuffer, StoppedBlocks};
use crate::logging::LoggingSetup;

/// What the single output stream held while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedOutput {
    /// What the formatter wrote, which is the lines inside stopped blocks and
    /// the plain lines outside them.
    pub stderr: String,
    /// What the annotation layer wrote, which is the command lines outside
    /// stopped blocks.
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
        let is_command = |line: &&str| line.starts_with("::");
        let commands: Vec<&str> =
            split.outside.iter().copied().filter(is_command).collect();
        let plain = split.outside.iter().copied().filter(|l| !is_command(l));
        let stderr: Vec<&str> =
            split.inside.iter().copied().chain(plain).collect();
        Self {
            stderr: StoppedBlocks::join_lines(&stderr),
            out: StoppedBlocks::join_lines(&commands),
            stream: written.clone(),
        }
    }
}
