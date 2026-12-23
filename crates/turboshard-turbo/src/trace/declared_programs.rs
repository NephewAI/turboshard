//! The programs that a declared package brings, for which pnpm writes launchers
//! in `.bin`.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

use super::blob::BlobId;
use super::ignored::join_child;
use super::link_read::{LINKED, LinkBase};
use super::lock_document::{EntryKey, LockDocument};
use super::repo_path::RepoPath;

/// The file name of a package's manifest.
const MANIFEST: &str = "package.json";
/// The fields of a manifest that name a package's programs.
const PROGRAM_FIELDS: [&str; 2] = ["bin", "directories"];

/// What the lockfile says of a package version, whatever its peers.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct PackageEntry {
    /// Whether the package has programs.
    has_bin: bool,
}

/// # Declared Programs
///
/// Which packages have programs: the versions that the lockfile installs and
/// the packages of the workspace.
#[derive(Debug, Default)]
pub(super) struct DeclaredPrograms {
    /// The installed versions, by key without patch and peers.
    installed: BTreeMap<EntryKey, PackageEntry>,
    /// The id of what each workspace package's manifest says of its programs.
    workspace: BTreeMap<RepoPath, BlobId>,
}

impl DeclaredPrograms {
    /// Takes the installed versions out of `document`, and reads the manifests
    /// of its importers, which `read` gives by their path in the repository.
    pub(super) fn take_programs(
        document: &mut LockDocument,
        read: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let importers = document.importers.keys();
        let workspace = importers.filter_map(|key| {
            let directory = LinkBase::Hoisted.resolve_link(&key.0);
            let manifest = read(&join_child(&directory.0, MANIFEST))?;
            Some((directory, Self::hash_programs(&manifest)?))
        });
        Self {
            workspace: workspace.collect(),
            installed: std::mem::take(&mut document.packages),
        }
    }

    /// Hashes what the text of a `package.json` says of the package's programs,
    /// or gives `None` when it has none.
    fn hash_programs(manifest: &str) -> Option<BlobId> {
        let manifest = serde_json::from_str::<Value>(manifest).ok()?;
        let fields = PROGRAM_FIELDS.map(|field| manifest.get(field));
        fields.iter().any(Option::is_some).then(|| {
            let named = serde_json::json!(fields).to_string();
            BlobId::hash_bytes(named.as_bytes())
        })
    }

    /// Joins what is `declared` in `base` and has programs. A package of the
    /// workspace comes with the id of its programs, because no version tells
    /// them apart.
    pub(super) fn join_declared(
        &self,
        base: &LinkBase,
        declared: Vec<(&str, &str)>,
    ) -> Option<String> {
        let named = declared.into_iter().filter_map(|(name, version)| {
            if let Some(path) = version.strip_prefix(LINKED) {
                let programs = self.workspace.get(&base.resolve_link(path))?;
                Some(format!("{name}={version}#{programs}"))
            } else {
                self.has_programs(name, version)
                    .then(|| format!("{name}={version}"))
            }
        });
        let named: Vec<String> = named.collect();
        (!named.is_empty()).then(|| named.join(" "))
    }

    /// Whether the package that `name` at `version` leads to in the store has
    /// programs. The version of an alias is its target's key.
    fn has_programs(&self, name: &str, version: &str) -> bool {
        let keys = [format!("{name}@{version}"), version.to_owned()];
        keys.iter()
            .filter_map(|key| key.split('(').next())
            .filter_map(|key| self.installed.get(&EntryKey(key.to_owned())))
            .any(|package| package.has_bin)
    }
}

#[cfg(test)]
mod declared_programs_tests;
