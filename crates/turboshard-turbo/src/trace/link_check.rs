//! Turns the links a task looked through into what the recording commit's
//! lockfile says of them, checked against what is on disk.

use std::path::Path;

use super::disk_link::DiskLink;
use super::installed_lock::InstalledLock;
use super::link_read::{LINKED, LinkBase, LinkRead};
use super::lookup::{LinkLookup, PROGRAMS};

/// What of the lockfile decides a link.
enum LinkScope {
    /// What it says of the directory of links that holds the link.
    Directory(LinkBase),
    /// The workspace, which has the package of that name in this directory.
    Package(String),
    /// All of it, since pnpm chose the link from the whole.
    WholeLockfile,
}

impl LinkScope {
    /// The scope of a look at the whole directory `from`, which pnpm fills by
    /// its own choice where it hoists.
    fn from_listing(from: LinkBase, listed: bool) -> Self {
        if listed && from == LinkBase::Hoisted {
            Self::WholeLockfile
        } else {
            Self::Directory(from)
        }
    }
}

/// A lookup whose link on disk is not what the lockfile installs.
pub(super) struct UnansweredLink(pub(super) String);

impl InstalledLock {
    /// Records one lookup, whose link must be what the lockfile says where
    /// there is one; `None` for a look that says nothing, such as a check
    /// that a directory of links exists.
    pub(super) fn record_lookup(
        &self,
        root: &Path,
        lookup: &LinkLookup,
        listed: bool,
    ) -> Result<Option<LinkRead>, UnansweredLink> {
        let link = DiskLink::read_link(&root.join(lookup.to_link_path()));
        if lookup.is_every_name() && !listed && link.is_present {
            return Ok(None);
        }
        self.name_base(&lookup.base)
            .and_then(|from| {
                if lookup.is_every_name() {
                    Some(LinkScope::from_listing(from, listed))
                } else {
                    self.find_scope(from, &lookup.name, &link, root)
                }
            })
            .map(|scope| Some(self.read_scope(scope, &lookup.name)))
            .ok_or_else(|| UnansweredLink(lookup.to_link_path()))
    }

    /// Finds what of the lockfile decides the `link` of `name` in `from`;
    /// `None` when the link is not what the lockfile installs.
    fn find_scope(
        &self,
        from: LinkBase,
        name: &str,
        link: &DiskLink,
        root: &Path,
    ) -> Option<LinkScope> {
        if !link.is_present {
            return Some(LinkScope::Directory(from));
        }
        if name == PROGRAMS {
            return Some(LinkScope::from_listing(from, true));
        }
        if let Some(version) = self.edges.find_declared(&from, name) {
            version
                .strip_prefix(LINKED)
                .map_or_else(
                    || self.is_as_declared(version, name, link),
                    |path| {
                        let origin = root.join(from.link_origin());
                        link.leads_to(&origin.join(path))
                    },
                )
                .then_some(LinkScope::Directory(from))
        } else {
            (from.is_open() && self.is_installed(link, root))
                .then(|| self.choose_scope(&from, name, link, root))
        }
    }

    /// Finds what decides an installed link that the lockfile does not declare
    /// in `from`: pnpm's rule for hoisting where that accounts for it.
    fn choose_scope(
        &self,
        from: &LinkBase,
        name: &str,
        link: &DiskLink,
        root: &Path,
    ) -> LinkScope {
        let hoisted = &self.edges.hoisted;
        let is_ruled = self.hoists_by_rule && *from == LinkBase::Hoisted;
        let package = link
            .find_directory(root)
            .filter(|directory| self.edges.has_importer(directory));
        match package {
            Some(directory) if is_ruled && !hoisted.has_name(name) => {
                LinkScope::Package(directory.to_owned())
            }
            None if is_ruled && hoisted.find_choice(name).is_some() => {
                LinkScope::Directory(LinkBase::HoistedChoice)
            }
            _ => LinkScope::WholeLockfile,
        }
    }

    /// Reads what the lockfile says of `name` in the scope.
    fn read_scope(&self, scope: LinkScope, name: &str) -> LinkRead {
        let (from, name) = match scope {
            LinkScope::Directory(from) => (from, name),
            LinkScope::Package(directory) => {
                return LinkRead::from_package(name, &directory);
            }
            LinkScope::WholeLockfile => {
                return LinkRead::from_lockfile(&self.edges);
            }
        };
        let answer = self.edges.answer_lookup(&from, name);
        let name = name.to_owned();
        LinkRead { from, name, answer }
    }
}

#[cfg(test)]
mod link_check_tests;
