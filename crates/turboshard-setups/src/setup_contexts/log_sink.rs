//! Where a setup's log lines go.

use std::fmt;
use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use actions_rs::WorkflowCommand;
use secrecy::{ExposeSecret, SecretString};

/// Where a setup's group of log lines goes, whole, so groups never interleave.
#[derive(Clone)]
pub struct LogSink(Arc<Mutex<LogWriter>>);

/// Anything logs can be written to.
type LogWriter = Box<dyn Write + Send>;

impl fmt::Debug for LogSink {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("LogSink")
    }
}

impl<W: Write + Send + 'static> From<W> for LogSink {
    /// Writes to the writer, such as stdout where the runner reads commands.
    fn from(writer: W) -> Self {
        Self(Arc::new(Mutex::new(Box::new(writer))))
    }
}

impl LogSink {
    /// Asks the runner to mask each line of the secret from here on.
    pub(in super::super) fn mask_secret_lines(&self, secret: &SecretString) {
        let lines = secret
            .expose_secret()
            .lines()
            .filter(|line| !line.is_empty());
        lines.for_each(|line| {
            let mask = WorkflowCommand::new("add-mask").message(line);
            self.write_piece(&format!("{mask}\n"));
        });
    }

    /// Writes the text as one piece.
    pub(in super::super) fn write_piece(&self, text: &str) {
        let mut writer = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        writer.write_all(text.as_bytes()).ok();
        writer.flush().ok();
    }
}
