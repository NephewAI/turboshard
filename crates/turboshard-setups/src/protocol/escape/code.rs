//! The characters command text escapes.

use std::str::FromStr;

/// A character that command text escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EscapeCode {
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

impl EscapeCode {
    /// The character an escape stands for.
    pub(super) const fn as_char(self) -> char {
        match self {
            Self::Percent => '%',
            Self::Cr => '\r',
            Self::Lf => '\n',
            Self::Colon => ':',
            Self::Comma => ',',
        }
    }
}

impl FromStr for EscapeCode {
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
