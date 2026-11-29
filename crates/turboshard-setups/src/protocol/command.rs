//! The commands a step writes to stdout, read.

mod head;

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use self::head::{CommandHead, CommandName};
use super::annotation::RunAnnotation;
use super::error::ProtocolError;
use super::level::AnnotationLevel;

/// A command a step wrote to stdout, as the runner reads it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum WorkflowCommand {
    /// `::error`, `::warning` or `::notice`.
    RunAnnotation(AnnotationLevel, RunAnnotation),
    /// `::group::`, which folds the lines up to the matching end.
    Group(String),
    /// `::endgroup::`.
    EndGroup,
    /// `::add-mask::`, which hides a value in the log from here on.
    AddMask(String),
}

impl FromStr for WorkflowCommand {
    type Err = ProtocolError;

    fn from_str(line: &str) -> Result<Self, ProtocolError> {
        let head = CommandHead::parse_head(line)?;
        let data = head.data;
        match head.name {
            CommandName::RunAnnotation(level) => {
                RunAnnotation::read_annotation(data, head.properties)
                    .map(|annotation| Self::RunAnnotation(level, annotation))
            }
            CommandName::Group => Ok(Self::Group(data)),
            CommandName::EndGroup => Ok(Self::EndGroup),
            CommandName::AddMask => Ok(Self::AddMask(data)),
        }
    }
}

#[cfg(test)]
mod tests;
