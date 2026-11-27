//! The commands a protocol writes to the log.

use std::io::Write;

use super::Protocol;
use super::annotation::Annotation;
use super::command::{Shown, WorkflowCommand};
use super::error::ProtocolError;
use super::group::{Group, Opened};
use super::level::Level;
use super::text::Title;
use crate::environment::Secret;

impl<L: Write, F: Write> Protocol<L, F> {
    /// Writes one workflow command as a line of the log.
    pub fn emit(
        &mut self,
        command: &WorkflowCommand,
    ) -> Result<(), ProtocolError> {
        self.show(&command.shown())
    }

    /// Writes a borrowed command as a line of the log.
    pub(super) fn show(
        &mut self,
        command: &Shown<'_>,
    ) -> Result<(), ProtocolError> {
        Ok(writeln!(self.log, "{command}")?)
    }

    /// Shows an annotation of the given level.
    pub fn annotate(
        &mut self,
        level: Level,
        annotation: &Annotation,
    ) -> Result<(), ProtocolError> {
        self.show(&Shown::Annotation(level, annotation))
    }

    /// Hides each line of a secret in the log from here on.
    pub fn mask(&mut self, secret: &Secret) -> Result<(), ProtocolError> {
        let mut lines = secret.as_ref().lines().filter(|line| !line.is_empty());
        lines.try_for_each(|line| self.show(&Shown::AddMask(line)))
    }

    /// Opens a log group, which ends when the returned guard drops.
    pub fn group(&mut self, title: &Title) -> Opened<'_, L, F> {
        self.show(&Shown::Group(title))?;
        Ok(Group { protocol: self })
    }
}

#[cfg(test)]
mod tests;
