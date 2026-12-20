//! The part of a `package.json` that decides how other packages resolve
//! against it, so an edit elsewhere in the file does not count as a change.

use serde_json::{Map, Value};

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
/// let before = br#"{"name":"a","version":"1.0.0","exports":"./i.js"}"#;
/// let after = br#"{"name":"a","version":"2.0.0","exports":"./i.js"}"#;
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
    /// # Read Manifest
    ///
    /// Fingerprints the manifest text, or gives `None` for text that is not a
    /// JSON object.
    #[must_use]
    pub fn read_manifest(bytes: &[u8]) -> Option<Self> {
        let Value::Object(fields) = serde_json::from_slice(bytes).ok()? else {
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
