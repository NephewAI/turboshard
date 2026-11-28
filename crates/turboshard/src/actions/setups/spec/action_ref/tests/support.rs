//! The text of a commit.

use std::fmt::Write;

/// The text of a commit from twenty bytes.
pub(super) fn commit(bytes: &[u8; 20]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        write!(text, "{byte:02x}").ok();
        text
    })
}
