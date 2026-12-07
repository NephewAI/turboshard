//! A hex artifact hash.

use sha2::{Digest, Sha256};

/// Sixteen hex characters from `parts`, the form turbo's hashes take.
pub(super) fn hash_parts(parts: &[&str]) -> String {
    let digest = parts.iter().fold(Sha256::new(), |digest, part| {
        digest.chain_update(part.as_bytes()).chain_update([0])
    });
    let head = digest.finalize().first_chunk::<8>().copied();
    format!("{:016x}", head.map_or(0, u64::from_be_bytes))
}
