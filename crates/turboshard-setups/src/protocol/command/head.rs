//! A command line split into its parts.

use std::str::FromStr;

use super::{AnnotationLevel, ProtocolError};
use crate::protocol::escape::EscapeCodes;

/// The name after the leading `::`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CommandName {
    /// An annotation of this level.
    RunAnnotation(AnnotationLevel),
    /// `group`.
    Group,
    /// `endgroup`.
    EndGroup,
    /// `add-mask`.
    AddMask,
}

/// A command line's name, its properties and its unescaped data.
pub(super) struct CommandHead<'a> {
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
            "notice" => Ok(Self::RunAnnotation(AnnotationLevel::Notice)),
            "warning" => Ok(Self::RunAnnotation(AnnotationLevel::Warning)),
            "error" => Ok(Self::RunAnnotation(AnnotationLevel::Error)),
            "group" => Ok(Self::Group),
            "endgroup" => Ok(Self::EndGroup),
            "add-mask" => Ok(Self::AddMask),
            _ => Err(()),
        }
    }
}

impl<'a> CommandHead<'a> {
    /// The parts of a line that starts `::name`.
    pub(super) fn parse_head(line: &'a str) -> Result<Self, ProtocolError> {
        let not_a_command = || ProtocolError::NotACommand {
            line: String::from(line),
        };
        let rest = line.strip_prefix("::").ok_or_else(not_a_command)?;
        let (head, data) = rest.split_once("::").ok_or_else(not_a_command)?;
        let (name, properties) = head.split_once(' ').unwrap_or((head, ""));
        let name = name.parse().map_err(|()| not_a_command())?;
        Ok(Self {
            name,
            properties,
            data: EscapeCodes::decode_escapes(data),
        })
    }
}
