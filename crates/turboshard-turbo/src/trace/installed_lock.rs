//! The lockfile of the repository as pnpm installed it.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::disk_link::DiskLink;
use super::link_read::LinkBase;
use super::lock_edges::LockEdges;
use super::lookup::{LinkLookup, LookupBase};
use super::reads::LOCKFILE;
use super::store_name::{DependencyPath, LONGEST_NAME};

/// Where pnpm writes what it installed.
pub(super) const MODULES_STATE: &str = "node_modules/.modules.yaml";

/// What pnpm records of its install that the check needs.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ModulesState {
    /// The longest store directory name.
    virtual_store_dir_max_length: Option<usize>,
}

/// The name of a directory in the store.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct StoreDirectory(String);

/// The lockfile as installed, read once for a run.
#[derive(Debug)]
pub(super) struct InstalledLock {
    /// What the lockfile declares.
    pub(super) edges: LockEdges,
    /// The snapshot key of each store directory.
    stores: BTreeMap<StoreDirectory, String>,
    /// The longest store directory name.
    pub(super) longest: usize,
    /// Whether every hoisted link leads where pnpm's rule for picking among
    /// instances says, so that the rule can speak for another commit.
    pub(super) hoists_by_rule: bool,
}

impl InstalledLock {
    /// Reads the lockfile of the repository at `root`.
    pub(super) fn read_installed(root: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(root.join(LOCKFILE)).ok()?;
        let read = |path: &str| std::fs::read_to_string(root.join(path)).ok();
        let edges = LockEdges::parse_edges(&text, read)?;
        let state = std::fs::read_to_string(root.join(MODULES_STATE))
            .ok()
            .and_then(|text| {
                serde_saphyr::from_str::<ModulesState>(&text).ok()
            });
        let longest = state
            .and_then(|state| state.virtual_store_dir_max_length)
            .unwrap_or(LONGEST_NAME);
        let stores = edges
            .list_snapshots()
            .map(|key| {
                let named = DependencyPath(key).name_directory(longest);
                (StoreDirectory(named), key.to_owned())
            })
            .collect();
        let hoists_by_rule =
            longest == LONGEST_NAME && Self::has_ruled_links(&edges, root);
        Some(Self {
            edges,
            stores,
            longest,
            hoists_by_rule,
        })
    }

    /// Whether each hoisted link at `root` leads to the instance that `edges`
    /// chooses. One that is absent, as for another platform's package, does
    /// not count against it.
    fn has_ruled_links(edges: &LockEdges, root: &Path) -> bool {
        edges.hoisted.list_choices().all(|(name, key)| {
            let lookup = LinkLookup {
                base: LookupBase::Hoisted,
                name: name.to_owned(),
            };
            let link = DiskLink::read_link(&root.join(lookup.to_link_path()));
            let store = DependencyPath(key).name_directory(LONGEST_NAME);
            !link.is_present || link.leads_through(|part| part == store)
        })
    }

    /// Names the lookup's base as another commit can, when it can.
    pub(super) fn name_base(&self, base: &LookupBase) -> Option<LinkBase> {
        match base {
            LookupBase::Importer(directory) => {
                Some(LinkBase::Importer(directory.clone()))
            }
            LookupBase::Store(id) => {
                let key = self.stores.get(&StoreDirectory(id.clone()))?;
                Some(LinkBase::Snapshot(key.clone()))
            }
            LookupBase::Hoisted => Some(LinkBase::Hoisted),
        }
    }

    /// Whether the link leads into a package the lockfile installs or to one
    /// of the workspace at `root`.
    pub(super) fn is_installed(&self, link: &DiskLink, root: &Path) -> bool {
        let is_store = |name: &str| {
            self.stores.contains_key(&StoreDirectory(name.to_owned()))
        };
        link.leads_through(is_store)
            || link
                .find_directory(root)
                .is_some_and(|directory| self.edges.has_importer(directory))
    }

    /// Whether the link leads to the installed `version` of `name`.
    pub(super) fn is_as_declared(
        &self,
        version: &str,
        name: &str,
        link: &DiskLink,
    ) -> bool {
        // An alias's version names its own package.
        let aliased =
            version.split('(').next().is_some_and(|v| v.contains('@'));
        let spelled = if aliased {
            version.to_owned()
        } else {
            format!("{name}@{version}")
        };
        let store = DependencyPath(&spelled).name_directory(self.longest);
        link.leads_through(|part| part == store)
    }
}
