//! The commands a step writes to stdout, read.

mod head;

use std::str::FromStr;

use bolero_generator::TypeGenerator;

use self::head::{CommandName, Head};
use super::annotation::Annotation;
use super::error::ProtocolError;
use super::level::Level;
use super::text::{Message, Title};

/// A command a step wrote to stdout, as the runner reads it.
#[derive(Debug, Clone, PartialEq, Eq, TypeGenerator)]
pub enum WorkflowCommand {
    /// `::error`, `::warning` or `::notice`.
    Annotation(Level, Annotation),
    /// `::group::`, which folds the lines up to the matching end.
    Group(Title),
    /// `::endgroup::`.
    EndGroup,
    /// `::add-mask::`, which hides a value in the log from here on.
    AddMask(Message),
}

impl FromStr for WorkflowCommand {
    type Err = ProtocolError;

    fn from_str(line: &str) -> Result<Self, ProtocolError> {
        let head = Head::of(line)?;
        let data = head.data;
        match head.name {
            CommandName::Annotation(level) => {
                Annotation::read(Message::from(data), head.properties)
                    .map(|annotation| Self::Annotation(level, annotation))
            }
            CommandName::Group => Ok(Self::Group(Title::from(data))),
            CommandName::EndGroup => Ok(Self::EndGroup),
            CommandName::AddMask => Ok(Self::AddMask(Message::from(data))),
        }
    }
}

#[cfg(test)]
mod tests;
