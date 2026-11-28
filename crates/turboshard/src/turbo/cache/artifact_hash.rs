//! A hex artifact hash.

use std::fmt::Write as _;

use sha2::{Digest, Sha256};

text_type!(
    /// A hex artifact hash derived from a run, an attempt and a shard.
    ArtifactHash
);

impl ArtifactHash {
    /// Sixteen hex characters from `parts`, the form turbo's hashes take.
    pub(super) fn of(parts: &[&str]) -> Self {
        let mut digest = Sha256::new();
        for part in parts {
            digest.update(part.as_bytes());
            digest.update([0]);
        }
        let mut hex = String::new();
        for byte in digest.finalize().iter().take(8) {
            write!(hex, "{byte:02x}").ok();
        }
        Self::from(hex)
    }
}
