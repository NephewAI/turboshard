//! Command text unescaped.

mod code;

use self::code::EscapeCode;

/// Decodes the escapes in a command's text.
pub(super) struct EscapeCodes;

impl EscapeCodes {
    /// The text with every escape decoded, so `%250A` stays `%0A`.
    pub(super) fn decode_escapes(text: &str) -> String {
        let mut decoded = String::with_capacity(text.len());
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('%') {
            decoded.push_str(before);
            let code = after
                .get(..2)
                .and_then(|digits| digits.parse::<EscapeCode>().ok());
            decoded.push(code.map_or('%', EscapeCode::as_char));
            rest = after.get(code.map_or(0, |_| 2)..).unwrap_or_default();
        }
        decoded.push_str(rest);
        decoded
    }
}

#[cfg(test)]
mod tests;
