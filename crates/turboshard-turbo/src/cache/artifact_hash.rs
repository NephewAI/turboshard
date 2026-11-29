//! A hex artifact hash.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

/// Sixteen hex characters from `parts`, the form turbo's hashes take.
pub(super) fn hash_parts(parts: &[&str]) -> String {
    let digest = parts.iter().fold(Sha256::new(), |digest, part| {
        digest.chain_update(part.as_bytes()).chain_update([0])
    });
    digest
        .finalize()
        .iter()
        .take(8)
        .fold(String::new(), |mut hex, byte| {
            write!(hex, "{byte:02x}").ok();
            hex
        })
}
