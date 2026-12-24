//! The root manifest as the program that runs a task's script uses it.

use std::path::Path;
use std::time::SystemTime;

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::blob::BlobId;
use super::probe::{AccessKind, FileStamp, Probe};

/// The manifest at the root of the repository.
pub(super) const ROOT_MANIFEST: &str = "package.json";

/// The fields of a manifest that only an install uses.
const DEPENDENCY_LISTS: [&str; 4] = [
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// # Root Manifest Without Dependencies
///
/// The id of the root `package.json` without its dependency lists. That is all
/// of the file that `pnpm run` uses to start a script of another package: it
/// takes settings and the pnpm version from the root, and dependencies matter
/// only to an install.
///
/// # Examples
///
/// ```
/// use turboshard_turbo::RunnerManifest;
///
/// let before = r#"{"name":"root","devDependencies":{"vitest":"5.1.0"}}"#;
/// let after = r#"{"name":"root","devDependencies":{"vitest":"5.2.0"}}"#;
/// assert_eq!(
///     RunnerManifest::parse_manifest(before),
///     RunnerManifest::parse_manifest(after)
/// );
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
#[serde(transparent)]
pub struct RunnerManifest(BlobId);

impl RunnerManifest {
    /// # Parse Root Manifest
    ///
    /// Reads the text of a root `package.json`, or gives `None` when it is not
    /// a JSON object.
    #[must_use]
    pub fn parse_manifest(text: &str) -> Option<Self> {
        let mut manifest = serde_json::from_str::<Value>(text).ok()?;
        let fields = manifest.as_object_mut()?;
        fields.retain(|name, _| !DEPENDENCY_LISTS.contains(&name.as_str()));
        Some(Self(BlobId::hash_bytes(manifest.to_string().as_bytes())))
    }
}

/// The read of the root manifest by the program that runs the task's script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RunnerRead {
    /// What the file looked like when the task first touched it.
    pub(crate) stamp: FileStamp,
    /// What the file held for that program.
    pub(crate) manifest: RunnerManifest,
}

impl RunnerRead {
    /// Reads the manifest at `path` for a task that began at `started`, or
    /// gives `None` when no manifest is there.
    pub(super) fn read_manifest(
        path: &Path,
        started: SystemTime,
    ) -> Option<Self> {
        let probe = Probe::probe_path(path, AccessKind::Observe)
            .mark_changed_since(started);
        let text = std::fs::read_to_string(path).ok()?;
        let manifest = RunnerManifest::parse_manifest(&text)?;
        match probe {
            Probe::File(stamp) => Some(Self { stamp, manifest }),
            Probe::Directory(_) | Probe::Absent | Probe::Unknown => None,
        }
    }
}

#[cfg(test)]
mod runner_manifest_tests;
