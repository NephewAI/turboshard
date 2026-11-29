//! What the fake binary saw of its environment.

use super::case::Case;

/// The environment the fake binary saw, one `NAME=value` per line.
pub struct Seen<'a>(pub &'a Case);

impl Seen<'_> {
    /// The recorded lines, if the binary ran.
    pub fn env(&self) -> Option<String> {
        std::fs::read_to_string(self.0.path("seen.env")).ok()
    }
}
