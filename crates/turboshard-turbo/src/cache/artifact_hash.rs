//! A hex artifact hash.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

/// Sixteen hex characters from `parts`, the form turbo's hashes take.
pub(super) fn hash_parts(parts: &[&str]) -> String {
    let mut digest = Sha256::new();
    for part in parts {
        digest.update(part.as_bytes());
        digest.update([0]);
    }
    let mut hex = String::new();
    for byte in digest.finalize().iter().take(8) {
        write!(hex, "{byte:02x}").ok();
    }
    hex
}
