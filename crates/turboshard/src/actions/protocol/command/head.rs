//! A command line split into its parts.

use std::str::FromStr;

use super::{Level, Message, ProtocolError};
use crate::actions::protocol::escape::Escaped;

/// The name after the leading `::`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CommandName {
    /// An annotation of this level.
    Annotation(Level),
    /// `group`.
    Group,
    /// `endgroup`.
    EndGroup,
    /// `add-mask`.
    AddMask,
}

/// A command line's name, its properties and its unescaped data.
pub(super) struct Head<'a> {
    /// The command's name.
    pub(super) name: CommandName,
    /// The text of the properties, as written.
    pub(super) properties: &'a str,
    /// The text after the closing `::`.
    pub(super) data: String,
}

impl FromStr for CommandName {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "notice" => Ok(Self::Annotation(Level::Notice)),
            "warning" => Ok(Self::Annotation(Level::Warning)),
            "error" => Ok(Self::Annotation(Level::Error)),
            "group" => Ok(Self::Group),
            "endgroup" => Ok(Self::EndGroup),
            "add-mask" => Ok(Self::AddMask),
            _ => Err(()),
        }
    }
}

impl<'a> Head<'a> {
    /// The parts of a line that starts `::name`.
    pub(super) fn of(line: &'a str) -> Result<Self, ProtocolError> {
        let not_a_command = || ProtocolError::NotACommand {
            line: Message::from(line),
        };
        let rest = line.strip_prefix("::").ok_or_else(not_a_command)?;
        let (head, data) = rest.split_once("::").ok_or_else(not_a_command)?;
        let (name, properties) = head.split_once(' ').unwrap_or((head, ""));
        let name = name.parse().map_err(|()| not_a_command())?;
        Ok(Self {
            name,
            properties,
            data: Escaped::unescape(data),
        })
    }
}
