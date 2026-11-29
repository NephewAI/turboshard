//! The annotations a protocol writes to the log.

use std::io::Write;

use super::RunnerProtocol;
use super::annotation::RunAnnotation;
use super::error::ProtocolError;
use super::level::AnnotationLevel;

impl<L: Write, F: Write> RunnerProtocol<L, F> {
    /// Shows an annotation of the given level.
    pub fn write_annotation(
        &mut self,
        level: AnnotationLevel,
        annotation: &RunAnnotation,
    ) -> Result<(), ProtocolError> {
        Ok(annotation.to_command(level).issue_to(&mut self.log)?)
    }
}

#[cfg(test)]
mod tests;
