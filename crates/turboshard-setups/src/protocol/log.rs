//! The annotations a protocol writes to the log.

use std::io::Write;

use super::Protocol;
use super::annotation::Annotation;
use super::error::ProtocolError;
use super::level::Level;

impl<L: Write, F: Write> Protocol<L, F> {
    /// Shows an annotation of the given level.
    pub fn annotate(
        &mut self,
        level: Level,
        annotation: &Annotation,
    ) -> Result<(), ProtocolError> {
        Ok(annotation.to_command(level).issue_to(&mut self.log)?)
    }
}

#[cfg(test)]
mod tests;
