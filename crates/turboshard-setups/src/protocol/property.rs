//! An annotation's properties, as the runner names them.

use std::str::FromStr;

use super::error::ProtocolError;
use super::escape::Codes;
use turboshard_config::{SourceColumn, SourceLine};

/// A property of an annotation, as the runner names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Property {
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
pub(super) enum Setting {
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

impl FromStr for Property {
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

impl Property {
    /// The setting of a value, unless a number's value is not one.
    fn setting(self, value: String) -> Option<Setting> {
        match self {
            Self::Title => Some(Setting::Title(value)),
            Self::File => Some(Setting::File(value)),
            Self::Line => value.parse().ok().map(SourceLine).map(Setting::Line),
            Self::Col => value.parse().ok().map(SourceColumn).map(Setting::Col),
            Self::EndLine => {
                value.parse().ok().map(SourceLine).map(Setting::EndLine)
            }
            Self::EndColumn => {
                value.parse().ok().map(SourceColumn).map(Setting::EndColumn)
            }
        }
    }
}

impl FromStr for Setting {
    type Err = ProtocolError;

    fn from_str(pair: &str) -> Result<Self, ProtocolError> {
        let bad = || ProtocolError::BadProperty {
            property: String::from(pair),
        };
        let (name, value) = pair.split_once('=').ok_or_else(bad)?;
        let property = name.parse::<Property>().map_err(|()| bad())?;
        property.setting(Codes::decode(value)).ok_or_else(bad)
    }
}
