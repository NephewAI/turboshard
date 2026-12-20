//! The part of a `package.json` that decides how other packages resolve
//! against it, so an edit elsewhere in the file does not count as a change.

use std::path::Path;

use serde_json::{Map, Value};

use super::blob::BlobId;
use super::paths::RepoPath;

use crate::cache::hash::hash_parts;

/// The file name of a package manifest.
pub(super) const MANIFEST_FILE: &str = "package.json";

/// The fields of a manifest that other packages and tools resolve through.
const RESOLVING_FIELDS: [&str; 7] = [
    "name", "exports", "imports", "main", "module", "types", "type",
];

/// # Manifest Fingerprint
///
/// A hash of the fields of a `package.json` that change what a read of it
/// means to a task that does not own the package: its `name`, `exports`,
/// `imports`, `main`, `module`, `types`, `type` and the key set of its
/// `dependencies`.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::ManifestFingerprint;
///
/// let before = r#"{"name":"a","version":"1.0.0","exports":"./i.js"}"#;
/// let after = r#"{"name":"a","version":"2.0.0","exports":"./i.js"}"#;
/// assert_eq!(
///     ManifestFingerprint::read_manifest(before),
///     ManifestFingerprint::read_manifest(after)
/// );
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    bolero_generator::TypeGenerator,
)]
#[serde(transparent)]
pub struct ManifestFingerprint(
    #[generator(
        bolero_generator::produce::<String>()
            .with()
            .chars('a'..='f')
            .len(16usize..=16)
    )]
    String,
);

impl ManifestFingerprint {
    /// Fingerprints each manifest among the files read from the repository at
    /// `root`.
    pub(super) fn read_files(
        root: &Path,
        reads: &[(RepoPath, BlobId)],
    ) -> Vec<(RepoPath, Self)> {
        reads
            .iter()
            .filter(|(path, _)| {
                path.0.rsplit('/').next() == Some(MANIFEST_FILE)
            })
            .filter_map(|(path, _)| {
                let text = std::fs::read_to_string(root.join(path)).ok()?;
                Some((path.clone(), Self::read_manifest(&text)?))
            })
            .collect()
    }

    /// # Read Manifest
    ///
    /// Fingerprints the manifest text, or gives `None` for text that is not a
    /// JSON object.
    #[must_use]
    pub fn read_manifest(text: &str) -> Option<Self> {
        let Value::Object(fields) = serde_json::from_str(text).ok()? else {
            return None;
        };
        let kept: Map<String, Value> = RESOLVING_FIELDS
            .iter()
            .filter_map(|name| {
                Some(((*name).to_owned(), fields.get(*name)?.clone()))
            })
            .collect();
        let dependencies = fields
            .get("dependencies")
            .and_then(Value::as_object)
            .map(|names| {
                let mut keys: Vec<&String> = names.keys().collect();
                keys.sort();
                keys.into_iter().cloned().collect::<Vec<_>>().join("\0")
            })
            .unwrap_or_default();
        let kept = Value::Object(kept).to_string();
        Some(Self(hash_parts(&["manifest", &kept, &dependencies])))
    }
}

#[cfg(test)]
mod manifest_tests;
