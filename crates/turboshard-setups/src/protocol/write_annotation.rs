//! This module writes annotations to the log of a protocol.

use std::io::Write;

use super::RunnerProtocol;
use super::annotation::RunAnnotation;
use super::annotation_level::AnnotationLevel;
use crate::SetupError;

impl<L: Write, F: Write> RunnerProtocol<L, F> {
    /// # Write Annotation
    ///
    /// Shows an annotation of the given level on the run page by writing its
    /// command to the log.
    pub fn write_annotation(
        &mut self,
        level: AnnotationLevel,
        annotation: &RunAnnotation,
    ) -> Result<(), SetupError> {
        Ok(annotation.render_command(level).issue_to(&mut self.log)?)
    }
}

#[cfg(test)]
mod write_annotation_tests;
