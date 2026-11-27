//! The characters command text escapes.

use std::str::FromStr;

/// A character that command text escapes, and its escape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Code {
    /// `%` as `%25`.
    Percent,
    /// A carriage return as `%0D`.
    Cr,
    /// A line feed as `%0A`.
    Lf,
    /// `:` as `%3A`, in properties.
    Colon,
    /// `,` as `%2C`, in properties.
    Comma,
}

/// Where command text appears, which decides what it escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Escape {
    /// After the closing `::`.
    Data,
    /// A property's value.
    Property,
}

impl Code {
    /// The escape for a character, if it needs one in this place.
    pub(super) fn of(character: char, place: Escape) -> Option<Self> {
        match (character, place) {
            ('%', _) => Some(Self::Percent),
            ('\r', _) => Some(Self::Cr),
            ('\n', _) => Some(Self::Lf),
            (':', Escape::Property) => Some(Self::Colon),
            (',', Escape::Property) => Some(Self::Comma),
            _ => None,
        }
    }

    /// The character an escape stands for.
    pub(super) const fn character(self) -> char {
        match self {
            Self::Percent => '%',
            Self::Cr => '\r',
            Self::Lf => '\n',
            Self::Colon => ':',
            Self::Comma => ',',
        }
    }

    /// The escape as written.
    pub(super) const fn text(self) -> &'static str {
        match self {
            Self::Percent => "%25",
            Self::Cr => "%0D",
            Self::Lf => "%0A",
            Self::Colon => "%3A",
            Self::Comma => "%2C",
        }
    }
}

impl FromStr for Code {
    type Err = ();

    fn from_str(digits: &str) -> Result<Self, ()> {
        match digits {
            "25" => Ok(Self::Percent),
            "0D" => Ok(Self::Cr),
            "0A" => Ok(Self::Lf),
            "3A" => Ok(Self::Colon),
            "2C" => Ok(Self::Comma),
            _ => Err(()),
        }
    }
}
