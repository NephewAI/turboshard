//! The name pnpm gives the store directory of one installed instance.

use std::fmt::Write as _;

use sha2::{Digest as _, Sha256};

/// The longest store directory name pnpm writes unless it is told otherwise.
pub(super) const LONGEST_NAME: usize = 120;
/// How many characters of a long name's hash pnpm keeps.
const HASH_LENGTH: usize = 32;

/// # Dependency Path
///
/// A snapshot key of the lockfile, such as `a@1.0.0(b@2.0.0)`.
pub(super) struct DependencyPath<'a>(pub(super) &'a str);

impl DependencyPath<'_> {
    /// Writes the store directory's name as pnpm does, cut to `longest`
    /// characters with a hash of the whole when it is longer or has capitals.
    pub(super) fn name_directory(&self, longest: usize) -> String {
        let spelled = self.spell_flat();
        let file = spelled.starts_with("file+");
        let plain = spelled.len() <= longest
            && (file || spelled == spelled.to_lowercase());
        if plain {
            return spelled;
        }
        let digest = Sha256::digest(spelled.as_bytes());
        let hash = digest.iter().fold(String::new(), |mut hash, byte| {
            write!(hash, "{byte:02x}").ok();
            hash
        });
        let kept = longest.saturating_sub(HASH_LENGTH.saturating_add(1));
        let start: String = spelled.chars().take(kept).collect();
        let hash: String = hash.chars().take(HASH_LENGTH).collect();
        format!("{start}_{hash}")
    }

    /// The path with the characters a file name cannot hold replaced, and the
    /// peers' parentheses written as `_`.
    fn spell_flat(&self) -> String {
        let bare = self.0.strip_prefix('/').unwrap_or(self.0);
        let safe = bare
            .replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|', '#'], "+");
        if safe.contains('(') {
            let open = safe.strip_suffix(')').unwrap_or(&safe);
            open.replace(")(", "_").replace(['(', ')'], "_")
        } else {
            safe
        }
    }
}

#[cfg(test)]
mod store_name_tests;
