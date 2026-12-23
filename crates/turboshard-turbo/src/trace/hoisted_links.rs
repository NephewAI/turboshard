//! Which instance pnpm links under each name in its hoisted directory.

use std::collections::{BTreeMap, BTreeSet};

use super::link_read::LinkBase;
use super::lock_document::{
    DeclaredName, EntryKey, InstalledLink, LockDocument,
};
use super::store_name::{DependencyPath, LONGEST_NAME};

/// A name as pnpm compares it where it hoists, without regard to case.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct FoldedName(String);

impl FoldedName {
    /// Folds the case of `name`.
    fn from_name(name: &str) -> Self {
        Self(name.to_lowercase())
    }
}

/// The links of one package, with what pnpm orders packages by.
struct WalkedPackage<'a> {
    /// How many links from an importer pnpm met it; the importers are at 0.
    depth: usize,
    /// The name of its store directory, empty for the importers.
    folder: String,
    /// What it links.
    links: Vec<InstalledLink<'a>>,
}

/// A walk of the installed instances in pnpm's order, which finishes all that
/// one package leads to before it opens what the next one's links lead to.
#[derive(Default)]
struct GraphWalk<'a> {
    /// The instances met so far.
    met: BTreeSet<&'a EntryKey>,
    /// The packages opened so far.
    walked: Vec<WalkedPackage<'a>>,
}

impl<'a> GraphWalk<'a> {
    /// Walks everything that the importers lead to.
    fn walk_document(document: &'a LockDocument) -> Vec<WalkedPackage<'a>> {
        let mut walk = Self::default();
        let importers = document.list_importer_links();
        let first = walk.open_package(0, String::new(), importers);
        let mut waiting = vec![(1_usize, first)];
        while let Some((depth, level)) = waiting.pop() {
            let below = depth.saturating_add(1);
            let opened: Vec<_> = level
                .into_iter()
                .map(|key| {
                    let folder =
                        DependencyPath(&key.0).name_directory(LONGEST_NAME);
                    let links = document.list_instance_links(key);
                    (below, walk.open_package(depth, folder, links))
                })
                .collect();
            waiting.extend(opened.into_iter().rev());
        }
        walk.walked
    }

    /// Notes a package and lists the instances it is the first to lead to.
    fn open_package(
        &mut self,
        depth: usize,
        folder: String,
        links: Vec<InstalledLink<'a>>,
    ) -> Vec<&'a EntryKey> {
        let keys = links.iter().map(|link| link.key);
        let first = keys.filter(|key| self.met.insert(key)).collect();
        self.walked.push(WalkedPackage {
            depth,
            folder,
            links,
        });
        first
    }
}

/// One link of the hoisted directory.
#[derive(Debug)]
struct HoistedLink {
    /// The name it has.
    name: DeclaredName,
    /// The instance it leads to.
    key: EntryKey,
}

/// The instance pnpm links under each name in `node_modules/.pnpm/node_modules`
/// when it hoists every package there: of all the links in the lockfile that
/// have the name, the one of the package nearest to an importer, and of
/// several as near, the one whose store directory sorts first. A name that the
/// root declares is not hoisted.
#[derive(Debug)]
pub(super) struct HoistedLinks {
    /// The link made under each name.
    chosen: BTreeMap<FoldedName, HoistedLink>,
    /// The names that the root declares.
    declared: BTreeSet<FoldedName>,
}

impl HoistedLinks {
    /// Works out the links that an install of the lockfile makes.
    pub(super) fn from_document(document: &LockDocument) -> Self {
        let mut walked = GraphWalk::walk_document(document);
        walked.sort_by(|a, b| (a.depth, &a.folder).cmp(&(b.depth, &b.folder)));
        let root = LinkBase::Importer(String::new());
        let declared: BTreeSet<FoldedName> = document
            .list_declared(&root)
            .into_iter()
            .map(|(name, _)| FoldedName::from_name(name))
            .collect();
        let links = walked.iter().flat_map(|package| &package.links);
        let chosen = links
            .rev()
            .map(|link| {
                let choice = HoistedLink {
                    name: link.name.clone(),
                    key: link.key.clone(),
                };
                (FoldedName::from_name(&link.name.0), choice)
            })
            .filter(|(name, _)| !declared.contains(name))
            .collect();
        Self { chosen, declared }
    }

    /// The snapshot key of the instance linked as `name`, or `None` when no
    /// package of the store is.
    pub(super) fn find_choice(&self, name: &str) -> Option<&str> {
        let link = self.chosen.get(&FoldedName::from_name(name))?;
        (link.name.0 == name).then_some(link.key.0.as_str())
    }

    /// Whether pnpm links an instance under the name, here or in the root, so
    /// that a package of the workspace with that name may not be hoisted.
    pub(super) fn has_name(&self, name: &str) -> bool {
        let name = FoldedName::from_name(name);
        self.chosen.contains_key(&name) || self.declared.contains(&name)
    }

    /// Every linked name with the snapshot key of its instance.
    pub(super) fn list_choices(&self) -> impl Iterator<Item = (&str, &str)> {
        self.chosen
            .values()
            .map(|link| (link.name.0.as_str(), link.key.0.as_str()))
    }
}

#[cfg(test)]
mod hoisted_links_tests;
