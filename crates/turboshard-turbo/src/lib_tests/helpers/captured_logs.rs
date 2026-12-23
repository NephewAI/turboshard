//! The log lines of the test process, kept in memory for the tests to read.

use std::io;
use std::sync::{Mutex, OnceLock};

use tracing::Level;

/// The lines written so far.
static LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Set once the capturing subscriber is installed.
static INSTALLED: OnceLock<()> = OnceLock::new();

/// A writer that appends each line it is given to `LINES`.
struct LineSink;

impl io::Write for LineSink {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(bytes);
        let lines = text.lines().map(str::to_owned);
        LINES.lock().unwrap().extend(lines);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Starts capturing the process's log lines at debug level. Each test runs in
/// its own process under nextest, so the lines are the test's own.
pub(crate) fn capture_logs() {
    INSTALLED.get_or_init(|| {
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_max_level(Level::DEBUG)
            .with_writer(|| LineSink)
            .finish();
        tracing::subscriber::set_global_default(subscriber).unwrap();
    });
}

/// Reads the lines captured so far.
pub(crate) fn read_log_lines() -> Vec<String> {
    LINES.lock().unwrap().clone()
}
