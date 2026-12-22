//! The tables of a `pnpm-lock.yaml` that say what each link leads to.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::link_read::LinkBase;

/// The key of the root in the lockfile's importers.
const ROOT_IMPORTER: &str = ".";

/// A package's name, as a key of the lockfile's tables.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(transparent)]
pub(super) struct DeclaredName(pub(super) String);

/// An importer's directory or a snapshot's key.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(transparent)]
pub(super) struct EntryKey(pub(super) String);

/// A version as the lockfile spells it.
#[derive(Debug, Deserialize)]
#[serde(transparent)]
struct VersionSpec(String);

/// A dependency of an importer.
#[derive(Debug, Deserialize)]
pub(super) struct ImporterDependency {
    /// The version installed, with its patch and peers.
    version: VersionSpec,
}

/// The dependencies of one importer.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ImporterEntry {
    /// The regular ones.
    dependencies: BTreeMap<DeclaredName, ImporterDependency>,
    /// The development ones.
    dev_dependencies: BTreeMap<DeclaredName, ImporterDependency>,
    /// The optional ones.
    optional_dependencies: BTreeMap<DeclaredName, ImporterDependency>,
}

/// The dependencies of one installed instance.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct SnapshotEntry {
    /// The regular ones, with their peers.
    dependencies: BTreeMap<DeclaredName, String>,
    /// The optional ones.
    optional_dependencies: BTreeMap<DeclaredName, String>,
}

/// One document of a lockfile.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct LockDocument {
    /// The workspace's directories.
    pub(super) importers: BTreeMap<EntryKey, ImporterEntry>,
    /// The installed instances.
    pub(super) snapshots: BTreeMap<EntryKey, SnapshotEntry>,
}

impl LockDocument {
    /// The names and versions declared in `base`.
    pub(super) fn list_declared<'a>(
        &'a self,
        base: &LinkBase,
    ) -> Vec<(&'a str, &'a str)> {
        match base {
            LinkBase::Importer(directory) => self.list_importer(directory),
            LinkBase::Snapshot(key) => {
                let entry = self.snapshots.get(&EntryKey(key.clone()));
                entry
                    .into_iter()
                    .flat_map(|e| {
                        e.dependencies.iter().chain(&e.optional_dependencies)
                    })
                    .map(|(name, v)| (name.0.as_str(), v.as_str()))
                    .collect()
            }
            LinkBase::Hoisted | LinkBase::WholeLockfile => Vec::new(),
        }
    }

    /// The names and versions the importer at `directory` declares.
    fn list_importer(&self, directory: &str) -> Vec<(&str, &str)> {
        let key = if directory.is_empty() {
            ROOT_IMPORTER
        } else {
            directory
        };
        let entry = self.importers.get(&EntryKey(key.to_owned()));
        entry
            .into_iter()
            .flat_map(|e| {
                e.dependencies
                    .iter()
                    .chain(&e.dev_dependencies)
                    .chain(&e.optional_dependencies)
            })
            .map(|(name, dep)| (name.0.as_str(), dep.version.0.as_str()))
            .collect()
    }
}
