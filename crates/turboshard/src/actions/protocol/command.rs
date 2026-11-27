//! The commands the runner reads from stdout.

mod head;

use std::fmt::{self, Display};
use std::str::FromStr;

use bolero_generator::TypeGenerator;

use self::head::{CommandName, Head};
use super::annotation::Annotation;
use super::error::ProtocolError;
use super::escape::Escaped;
use super::level::Level;
use super::text::{Message, Title};

/// A command written to stdout for the runner to read.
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

/// A workflow command that borrows its text, so writing one copies nothing.
#[derive(Debug, Clone, Copy)]
pub(super) enum Shown<'a> {
    /// `::error`, `::warning` or `::notice`.
    Annotation(Level, &'a Annotation),
    /// `::group::`.
    Group(&'a Title),
    /// `::endgroup::`.
    EndGroup,
    /// `::add-mask::`.
    AddMask(&'a str),
}

impl WorkflowCommand {
    /// The command as a borrowed view.
    pub(super) fn shown(&self) -> Shown<'_> {
        match self {
            Self::Annotation(level, annotation) => {
                Shown::Annotation(*level, annotation)
            }
            Self::Group(title) => Shown::Group(title),
            Self::EndGroup => Shown::EndGroup,
            Self::AddMask(value) => Shown::AddMask(value.as_ref()),
        }
    }
}

impl Display for Shown<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Annotation(level, annotation) => {
                let message = Escaped::data(annotation.message.as_ref());
                write!(f, "::{level}{}::{message}", annotation.properties())
            }
            Self::Group(title) => {
                write!(f, "::group::{}", Escaped::data(title.as_ref()))
            }
            Self::EndGroup => f.write_str("::endgroup::"),
            Self::AddMask(value) => {
                write!(f, "::add-mask::{}", Escaped::data(value))
            }
        }
    }
}

impl Display for WorkflowCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.shown().fmt(f)
    }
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
