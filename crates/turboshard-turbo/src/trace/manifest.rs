//! The part of a `package.json` that decides how other packages resolve
//! against it, so an edit elsewhere in the file does not count as a change.

use std::path::Path;

use serde_json::{Map, Value};

use super::blob::BlobId;
use super::paths::RepoPath;
use super::subpaths::Subpaths;

use crate::cache::hash::hash_parts;

/// The file name of a package manifest.
pub(super) const MANIFEST_FILE: &str = "package.json";

/// The file name of pnpm's workspace configuration.
pub(super) const WORKSPACE_FILE: &str = "pnpm-workspace.yaml";

/// The fields of a manifest that other packages and tools resolve through.
const RESOLVING_FIELDS: [&str; 5] = ["name", "main", "module", "types", "type"];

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
pub struct ManifestFingerprint {
    /// A hash of every other resolving field.
    #[generator(
        bolero_generator::produce::<String>()
            .with()
            .chars('a'..='f')
            .len(16usize..=16)
    )]
    rest: String,
    /// The `exports` subpaths, when that field is a table of them.
    #[serde(default, skip_serializing_if = "Subpaths::is_empty")]
    exports: Subpaths,
    /// The `imports` subpaths, when that field is a table of them.
    #[serde(default, skip_serializing_if = "Subpaths::is_empty")]
    imports: Subpaths,
}

impl ManifestFingerprint {
    /// A fingerprint with no subpaths and the hash `rest` of the other fields.
    pub(super) fn from_rest(rest: String) -> Self {
        Self {
            rest,
            exports: Subpaths::default(),
            imports: Subpaths::default(),
        }
    }

    /// # Is Unaffected By
    ///
    /// Whether a reader of the manifest this fingerprint was taken of, which
    /// is not the package itself, resolves everything the same way in the
    /// manifest `current` fingerprints. Added `exports` and `imports` subpaths
    /// that are not patterns change nothing a recorded specifier resolves to.
    #[must_use]
    pub fn is_unaffected_by(&self, current: &Self) -> bool {
        self.rest == current.rest
            && self.exports.is_grown_into(&current.exports)
            && self.imports.is_grown_into(&current.imports)
    }

    /// Fingerprints each manifest and the workspace file among the files read
    /// from the repository at `root`.
    pub(super) fn read_files(
        root: &Path,
        reads: &[(RepoPath, BlobId)],
    ) -> Vec<(RepoPath, Self)> {
        reads
            .iter()
            .filter_map(|(path, _)| {
                let text = std::fs::read_to_string(root.join(path)).ok()?;
                Some((path.clone(), Self::read_file(&path.0, &text)?))
            })
            .collect()
    }

    /// Fingerprints the text of the file at `path` when it is a manifest or the
    /// workspace file, and gives `None` for any other file.
    pub(super) fn read_file(path: &str, text: &str) -> Option<Self> {
        let name = path.rsplit('/').next();
        if name == Some(MANIFEST_FILE) {
            Self::read_manifest(text)
        } else if path == WORKSPACE_FILE {
            Self::read_workspace(text)
        } else {
            None
        }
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
        let (exports, exports_field) =
            Subpaths::split_field(&fields, "exports", '.');
        let (imports, imports_field) =
            Subpaths::split_field(&fields, "imports", '#');
        let kept: Map<String, Value> = RESOLVING_FIELDS
            .iter()
            .filter_map(|name| {
                Some(((*name).to_owned(), fields.get(*name)?.clone()))
            })
            .chain(exports_field.map(|value| ("exports".to_owned(), value)))
            .chain(imports_field.map(|value| ("imports".to_owned(), value)))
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
        Some(Self {
            rest: hash_parts(&["manifest", &kept, &dependencies]),
            exports,
            imports,
        })
    }
}

#[cfg(test)]
mod manifest_tests;
