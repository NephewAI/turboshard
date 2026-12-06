//! A `MakeWriter` whose events are written with commands stopped.

use std::fmt;
use std::io::{self, Write};

use actions_rs::log::{StopGuardTo, stop_commands_to};
use tracing_subscriber::fmt::MakeWriter;

/// A `MakeWriter` whose writers stop commands for each event.
#[derive(Debug, Clone, Copy)]
pub struct StoppingMakeWriter<M>(pub M);

/// One event's writer, which resumes commands when it drops.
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
mod tests;
