//! The process's stderr, as the one stream everything is written to.

use std::io::{self, Write};

use tracing_subscriber::fmt::MakeWriter;

/// Stderr, where the formatter, annotations and stop-commands all go.
#[derive(Debug, Clone, Copy)]
pub struct StandardError;

impl Write for StandardError {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        io::stderr().write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        io::stderr().flush()
    }
}

impl MakeWriter<'_> for StandardError {
    type Writer = io::Stderr;

    fn make_writer(&self) -> io::Stderr {
        io::stderr()
    }
}

#[cfg(test)]
mod tests;
