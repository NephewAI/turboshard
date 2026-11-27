//! A path segment, percent-encoded.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};

/// What a path segment keeps: unreserved characters.
const KEPT: &AsciiSet =
    &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

/// Text that shows as one percent-encoded path segment.
pub(super) struct Segment<'a>(pub(super) &'a str);

impl std::fmt::Display for Segment<'_> {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{}", utf8_percent_encode(self.0, KEPT))
    }
}
