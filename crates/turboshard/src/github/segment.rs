//! The percent-encoding of one URL path segment.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// The characters that a path segment keeps unencoded, which are the unreserved
/// ones.
const KEPT: &AsciiSet =
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

/// Text that displays as one percent-encoded path segment.
pub(super) struct PathSegment<'a>(pub(super) &'a str);

impl std::fmt::Display for PathSegment<'_> {
    /// Encodes text made only of dots as well, because a server would read it
    /// as path navigation.
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = self.0;
        if !text.is_empty() && text.chars().all(|c| c == '.') {
            return out.write_str(&"%2E".repeat(text.len()));
        }
        write!(out, "{}", utf8_percent_encode(text, KEPT))
    }
}

#[cfg(test)]
mod segment_tests;
