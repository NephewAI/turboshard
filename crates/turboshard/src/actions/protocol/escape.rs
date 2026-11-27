//! Command text escaped and unescaped.

mod code;

use std::fmt::{self, Display, Write as _};

use self::code::{Code, Escape};

/// Text escaped for a command.
pub(super) struct Escaped<'a> {
    /// The text.
    text: &'a str,
    /// Where it goes.
    place: Escape,
}

impl<'a> Escaped<'a> {
    /// Text after the closing `::`.
    pub(super) const fn data(text: &'a str) -> Self {
        Self {
            text,
            place: Escape::Data,
        }
    }

    /// A property's value.
    pub(super) const fn property(text: &'a str) -> Self {
        Self {
            text,
            place: Escape::Property,
        }
    }

    /// The text with every escape decoded, so `%250A` stays `%0A`.
    pub(super) fn unescape(text: &str) -> String {
        let mut decoded = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('%') {
            decoded.push_str(before);
            let code = after
                .get(..2)
                .and_then(|digits| digits.parse::<Code>().ok());
            decoded.push(code.map_or('%', Code::character));
            rest = after.get(code.map_or(0, |_| 2)..).unwrap_or_default();
        }
        decoded.push_str(rest);
        decoded
    }
}

impl Display for Escaped<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.text.chars().try_for_each(|character| {
            match Code::of(character, self.place) {
                Some(code) => f.write_str(code.text()),
                None => f.write_char(character),
            }
        })
    }
}

#[cfg(test)]
mod tests;
