//! The tables of a `pnpm-lock.yaml` that say what each link leads to.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::declared_programs::PackageEntry;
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

/// A link that an install makes to an instance in the store.
pub(super) struct InstalledLink<'a> {
    /// The name it has.
    pub(super) name: &'a DeclaredName,
    /// The instance it leads to.
    pub(super) key: &'a EntryKey,
}

/// One document of a lockfile.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(super) struct LockDocument {
    /// The workspace's directories.
    pub(super) importers: BTreeMap<EntryKey, ImporterEntry>,
    /// The package versions, by key without patch and peers.
    pub(super) packages: BTreeMap<EntryKey, PackageEntry>,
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
            LinkBase::Hoisted
            | LinkBase::HoistedChoice
            | LinkBase::WholeLockfile => Vec::new(),
        }
    }

    /// The links of every importer to the store, in pnpm's order.
    pub(super) fn list_importer_links(&self) -> Vec<InstalledLink<'_>> {
        let importers = self.importers.values();
        importers
            .flat_map(|e| {
                e.dev_dependencies
                    .iter()
                    .chain(&e.dependencies)
                    .chain(&e.optional_dependencies)
            })
            .filter_map(|(name, dep)| self.find_link(name, &dep.version.0))
            .collect()
    }

    /// The links of the instance `key` to others.
    pub(super) fn list_instance_links(
        &self,
        key: &EntryKey,
    ) -> Vec<InstalledLink<'_>> {
        let entry = self.snapshots.get(key).into_iter();
        entry
            .flat_map(|e| e.dependencies.iter().chain(&e.optional_dependencies))
            .filter_map(|(name, version)| self.find_link(name, version))
            .collect()
    }

    /// The link that `name` at `version` makes to the store, or `None` for one
    /// into the workspace. The version of an alias is its target's key.
    fn find_link<'a>(
        &'a self,
        name: &'a DeclaredName,
        version: &str,
    ) -> Option<InstalledLink<'a>> {
        let own = EntryKey(format!("{}@{version}", name.0));
        self.snapshots
            .get_key_value(&own)
            .or_else(|| {
                self.snapshots.get_key_value(&EntryKey(version.to_owned()))
            })
            .map(|(key, _)| InstalledLink { name, key })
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
