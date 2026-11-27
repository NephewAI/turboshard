//! Why an input didn't read.

use serde::de;

use super::{InputName, InputValue};
use crate::actions::protocol::Message;
use crate::exit::{Classified, Exit};

/// An input that doesn't read, or a command that doesn't exist.
#[derive(Debug, thiserror::Error)]
pub enum InputError {
    /// An input's value doesn't parse into its field.
    #[error("the action's inputs don't parse")]
    Invalid(#[from] FieldError),
    /// The `command` input is empty or absent.
    #[error("no `command` input: set `command:` to plan, run, gate or install")]
    NoCommand,
    /// The `command` input names no command.
    #[error(
        "unknown command `{given}`: set `command:` to plan, run, gate or \\
         install"
    )]
    UnknownCommand {
        /// What the input held.
        given: InputValue,
    },
}

/// One input's value that doesn't parse, with its name when known.
#[derive(Debug, thiserror::Error)]
pub enum FieldError {
    /// A message from serde, before the input is known.
    #[error("{message}")]
    Custom {
        /// What serde said.
        message: Message,
    },
    /// A message from serde about the input named.
    #[error("input `{input}`: {message}")]
    At {
        /// The input that failed.
        input: InputName,
        /// What serde said.
        message: Message,
    },
}

impl FieldError {
    /// The same error, naming the input it came from.
    pub(super) fn at(self, input: &InputName) -> Self {
        match self {
            Self::Custom { message } => Self::At {
                input: input.clone(),
                message,
            },
            at @ Self::At { .. } => at,
        }
    }

    /// A parse failure of one input.
    pub(super) fn parse(
        input: &InputName,
        error: &impl std::fmt::Display,
    ) -> Self {
        Self::At {
            input: input.clone(),
            message: Message::from(error.to_string()),
        }
    }
}

impl de::Error for FieldError {
    fn custom<T: std::fmt::Display>(message: T) -> Self {
        Self::Custom {
            message: Message::from(message.to_string()),
        }
    }
}

impl Classified for InputError {
    fn exit(&self) -> Exit {
        Exit::Config
    }
}
