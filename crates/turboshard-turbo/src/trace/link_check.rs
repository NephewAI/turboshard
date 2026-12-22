//! Turns the links a task looked through into what the recording commit's
//! lockfile says of them, checked against what is on disk.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::lock_edges::{LinkBase, LinkRead, LockEdges};
use super::lookup::{LinkLookup, LookupBase};
use super::store_name::DependencyPath;

/// The path of the lockfile.
const LOCKFILE: &str = "pnpm-lock.yaml";
/// Where pnpm writes what it installed.
const MODULES_STATE: &str = "node_modules/.modules.yaml";
/// The longest store directory name pnpm writes unless it is told otherwise.
const LONGEST_NAME: usize = 120;
/// What a version that names a workspace directory starts with.
const LINKED: &str = "link:";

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
    edges: LockEdges,
    /// The snapshot key of each store directory.
    stores: BTreeMap<StoreDirectory, String>,
    /// The longest store directory name.
    longest: usize,
}

/// A lookup the lockfile cannot answer for.
pub(super) struct UnansweredLink(pub(super) String);

impl InstalledLock {
    /// Reads the lockfile of the repository at `root`.
    pub(super) fn read_installed(root: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(root.join(LOCKFILE)).ok()?;
        let edges = LockEdges::parse_edges(&text)?;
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
        Some(Self {
            edges,
            stores,
            longest,
        })
    }

    /// Names the lookup's base as another commit can, when it can.
    fn name_base(&self, base: &LookupBase) -> Option<LinkBase> {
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

    /// Records one lookup, whose link must be what the lockfile says where
    /// there is one; `None` for a look that says nothing, such as a check
    /// that a directory of links exists.
    pub(super) fn record_lookup(
        &self,
        root: &Path,
        lookup: &LinkLookup,
        listed: bool,
    ) -> Result<Option<LinkRead>, UnansweredLink> {
        let path = root.join(lookup.to_link_path());
        let present = std::fs::symlink_metadata(&path).is_ok();
        if lookup.is_every_name() && !listed && present {
            return Ok(None);
        }
        let unanswered = || UnansweredLink(lookup.to_link_path());
        let from = self.name_base(&lookup.base).ok_or_else(unanswered)?;
        let answerable = if lookup.is_every_name() {
            from != LinkBase::Hoisted || !listed
        } else {
            !present || self.is_as_declared(&from, &lookup.name, path)
        };
        answerable.then_some(()).ok_or_else(unanswered)?;
        let answer = self.edges.answer_lookup(&from, &lookup.name);
        Ok(Some(LinkRead {
            from,
            name: lookup.name.clone(),
            answer,
        }))
    }

    /// Whether the link at `path` leads where `base` declares for `name`.
    fn is_as_declared(
        &self,
        base: &LinkBase,
        name: &str,
        path: PathBuf,
    ) -> bool {
        let Some(version) = self.edges.find_declared(base, name) else {
            return false;
        };
        if version.starts_with(LINKED) {
            return true;
        }
        // An alias's version names its own package.
        let aliased = version.split('(').next().is_some_and(|v| {
            v.char_indices().any(|(at, c)| at > 0 && c == '@')
        });
        let spelled = if aliased {
            version.to_owned()
        } else {
            format!("{name}@{version}")
        };
        let store = DependencyPath(&spelled).name_directory(self.longest);
        std::fs::canonicalize(path).is_ok_and(|target| {
            target
                .components()
                .any(|part| part.as_os_str() == store.as_str())
        })
    }
}

#[cfg(test)]
mod link_check_tests;
