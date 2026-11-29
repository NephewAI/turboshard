//! Shared by the logging and exit properties.

use crate::logging::Logging;
use crate::tests::support::Capture;

/// What stderr and stdout got while some code ran under a subscriber.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captured {
    /// What the formatter wrote.
    pub stderr: String,
    /// What the annotation layer wrote.
    pub out: String,
}

impl Captured {
    /// Runs `raise` under `logging`'s subscriber and returns what it wrote.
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
