//! The writer factory that stops workflow commands while each log event is
//! written.

use std::fmt;
use std::io::{self, Write};

use actions_rs::log::{StopGuardTo, stop_commands_to};
use tracing_subscriber::fmt::MakeWriter;

/// # Command-Stopping Writer Factory
///
/// A `MakeWriter` wrapper whose writers stop workflow command processing for
/// the length of each event, so that logged text can never run as a command.
#[derive(Debug, Clone, Copy)]
pub struct StoppingMakeWriter<M>(pub M);

/// # Stopped Event Writer
///
/// The writer for one event. It resumes workflow command processing when it
/// drops, and it fails every write if commands could not be stopped.
pub struct StoppedEvent<W: Write>(io::Result<StopGuardTo<W>>);

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for StoppingMakeWriter<M> {
    type Writer = StoppedEvent<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        StoppedEvent(stop_commands_to(self.0.make_writer()))
    }
}

impl<W: Write> fmt::Debug for StoppedEvent<W> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoppedEvent").finish_non_exhaustive()
    }
}

impl<W: Write> Write for StoppedEvent<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.as_mut().map_or_else(
            |error| Err(io::Error::from(error.kind())),
            |guard| guard.write(bytes),
        )
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.as_mut().map_or_else(
            |error| Err(io::Error::from(error.kind())),
            Write::flush,
        )
    }
}

#[cfg(test)]
mod stopping_make_writer_tests;
