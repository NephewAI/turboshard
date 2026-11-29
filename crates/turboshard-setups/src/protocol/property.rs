//! An annotation's properties, as the runner names them.

use std::str::FromStr;

use super::error::ProtocolError;
use super::escape::EscapeCodes;
use turboshard_config::{SourceColumn, SourceLine};

/// A property of an annotation, as the runner names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CommandProperty {
    /// `title`.
    Title,
    /// `file`.
    File,
    /// `line`.
    Line,
    /// `col`.
    Col,
    /// `endLine`.
    EndLine,
    /// `endColumn`.
    EndColumn,
}

/// A property with its value, as `name=value` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum PropertySetting {
    /// `title`.
    Title(String),
    /// `file`.
    File(String),
    /// `line`.
    Line(SourceLine),
    /// `col`.
    Col(SourceColumn),
    /// `endLine`.
    EndLine(SourceLine),
    /// `endColumn`.
    EndColumn(SourceColumn),
}

impl FromStr for CommandProperty {
    type Err = ();

    fn from_str(name: &str) -> Result<Self, ()> {
        match name {
            "title" => Ok(Self::Title),
            "file" => Ok(Self::File),
            "line" => Ok(Self::Line),
            "col" => Ok(Self::Col),
            "endLine" => Ok(Self::EndLine),
            "endColumn" => Ok(Self::EndColumn),
            _ => Err(()),
        }
    }
}

impl CommandProperty {
    /// The setting of a value, unless a number's value is not one.
    fn to_setting(self, value: String) -> Option<PropertySetting> {
        match self {
            Self::Title => Some(PropertySetting::Title(value)),
            Self::File => Some(PropertySetting::File(value)),
            Self::Line => value
                .parse()
                .ok()
                .map(SourceLine)
                .map(PropertySetting::Line),
            Self::Col => value
                .parse()
                .ok()
                .map(SourceColumn)
                .map(PropertySetting::Col),
            Self::EndLine => value
                .parse()
                .ok()
                .map(SourceLine)
                .map(PropertySetting::EndLine),
            Self::EndColumn => value
                .parse()
                .ok()
                .map(SourceColumn)
                .map(PropertySetting::EndColumn),
        }
    }
}

impl FromStr for PropertySetting {
    type Err = ProtocolError;

    fn from_str(pair: &str) -> Result<Self, ProtocolError> {
        let bad = || ProtocolError::BadProperty {
            property: String::from(pair),
        };
        let (name, value) = pair.split_once('=').ok_or_else(bad)?;
        let property = name.parse::<CommandProperty>().map_err(|()| bad())?;
        property
            .to_setting(EscapeCodes::decode_escapes(value))
            .ok_or_else(bad)
    }
}
