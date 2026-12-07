//! A path segment, percent-encoded.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// What a path segment keeps: unreserved characters.
const KEPT: &AsciiSet =
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

/// Text that shows as one percent-encoded path segment.
pub(super) struct PathSegment<'a>(pub(super) &'a str);

impl std::fmt::Display for PathSegment<'_> {
    /// Encodes dots-only text too, which a server would read as navigation.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = self.0;
        if !text.is_empty() && text.chars().all(|c| c == '.') {
            return out.write_str(&"%2E".repeat(text.len()));
        }
        write!(out, "{}", utf8_percent_encode(text, KEPT))
    }
}

#[cfg(test)]
mod tests;
