//! The fingerprint of pnpm's workspace configuration file.

use serde_json::{Map, Value};

use super::manifest::ManifestFingerprint;
use crate::cache::hash::hash_parts;

/// The settings of the workspace file that reach tests through the lockfile,
/// so a change to one does not count as a change of the file.
const LOCKFILE_SETTINGS: [&str; 5] = [
    "catalog",
    "catalogs",
    "overrides",
    "packageExtensions",
    "patchedDependencies",
];

impl ManifestFingerprint {
    /// # Read Workspace File
    ///
    /// Fingerprints the text of a `pnpm-workspace.yaml` by every setting but
    /// the ones the lockfile carries (`catalog`, `catalogs`, `overrides`,
    /// `packageExtensions` and `patchedDependencies`), or gives `None` for text
    /// that is not a YAML mapping.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::ManifestFingerprint;
    ///
    /// let before = "packages: [apps/*]\noverrides:\n  a: 1.0.0\n";
    /// let after = "packages: [apps/*]\noverrides:\n  a: 2.0.0\n";
    /// assert_eq!(
    ///     ManifestFingerprint::read_workspace(before),
    ///     ManifestFingerprint::read_workspace(after)
    /// );
    /// ```
    #[must_use]
    pub fn read_workspace(text: &str) -> Option<Self> {
        let Value::Object(settings) = serde_saphyr::from_str(text).ok()? else {
            return None;
        };
        let kept: Map<String, Value> = settings
            .into_iter()
            .filter(|(name, _)| !LOCKFILE_SETTINGS.contains(&name.as_str()))
            .collect();
        Some(Self::from_rest(hash_parts(&[
            "workspace",
            &Value::Object(kept).to_string(),
        ])))
    }
}
