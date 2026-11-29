//! An annotation's properties, as the runner names them.

use std::str::FromStr;

use super::error::ProtocolError;
use super::escape::Codes;
use super::position::{Column, Line};
use super::text::{Message, SourcePath, Title};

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
    Title(Title),
    /// `file`.
    File(SourcePath),
    /// `line`.
    Line(Line),
    /// `col`.
    Col(Column),
    /// `endLine`.
    EndLine(Line),
    /// `endColumn`.
    EndColumn(Column),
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
            Self::Title => Some(Setting::Title(Title::from(value))),
            Self::File => Some(Setting::File(SourcePath::from(value))),
            Self::Line => value.parse().ok().map(Line).map(Setting::Line),
            Self::Col => value.parse().ok().map(Column).map(Setting::Col),
            Self::EndLine => value.parse().ok().map(Line).map(Setting::EndLine),
            Self::EndColumn => {
                value.parse().ok().map(Column).map(Setting::EndColumn)
            }
        }
    }
}

impl FromStr for Setting {
    type Err = ProtocolError;

    fn from_str(pair: &str) -> Result<Self, ProtocolError> {
        let bad = || ProtocolError::BadProperty {
            property: Message::from(pair),
        };
        let (name, value) = pair.split_once('=').ok_or_else(bad)?;
        let property = name.parse::<Property>().map_err(|()| bad())?;
        property.setting(Codes::decode(value)).ok_or_else(bad)
    }
}
