//! The writer factory that stops workflow commands around the log events that
//! could start one.

use std::io::{self, Write};
use std::{fmt, mem};

use actions_rs::log::stop_commands_to;
use tracing_subscriber::fmt::MakeWriter;

use super::event_text::EventText;

/// # Command-Stopping Writer Factory
///
/// A `MakeWriter` wrapper whose writers stop workflow command processing
/// around each event that has a line the runner could read as a command, so
/// that logged text can never run as a command. Other events are written as
/// they are.
#[derive(Debug, Clone, Copy)]
pub struct StoppingMakeWriter<M>(pub M);

/// # Buffered Event Writer
///
/// The writer for one event. It holds the event's bytes and writes them on
/// flush or drop, between a stop and a resume command when some line could
/// start a command, and plain otherwise.
pub struct BufferedEvent<W: Write> {
    /// Where the event goes.
    writer: W,
    /// The event's bytes, written so far.
    bytes: Vec<u8>,
}

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for StoppingMakeWriter<M> {
    type Writer = BufferedEvent<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        BufferedEvent {
            writer: self.0.make_writer(),
            bytes: Vec::new(),
        }
    }
}

impl<W: Write> BufferedEvent<W> {
    /// Writes the lines to `writer` as one event, each ending in a newline.
    pub(crate) fn write_lines_to(
        writer: W,
        lines: impl IntoIterator<Item = String>,
    ) -> io::Result<()> {
        let mut event = Self {
            writer,
            bytes: Vec::new(),
        };
        lines
            .into_iter()
            .try_for_each(|line| writeln!(event, "{line}"))
            .and_then(|()| event.flush())
    }

    /// Writes the buffered bytes and empties the buffer.
    fn write_buffered(&mut self) -> io::Result<()> {
        let can_command = EventText(&self.bytes).can_start_command();
        let bytes = mem::take(&mut self.bytes);
        if bytes.is_empty() {
            Ok(())
        } else if can_command {
            stop_commands_to(&mut self.writer).and_then(|mut guard| {
                guard
                    .write_all(&bytes)
                    .and_then(|()| guard.finish())
                    .map(drop)
            })
        } else {
            self.writer.write_all(&bytes)
        }
    }
}

impl<W: Write> fmt::Debug for BufferedEvent<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BufferedEvent").finish_non_exhaustive()
    }
}

impl<W: Write> Write for BufferedEvent<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.write_buffered().and_then(|()| self.writer.flush())
    }
}

impl<W: Write> Drop for BufferedEvent<W> {
    fn drop(&mut self) {
        drop(self.write_buffered());
    }
}

#[cfg(test)]
mod stopping_make_writer_tests;
