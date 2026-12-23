//! What a pnpm lockfile says each link leads to.

use super::blob::BlobId;
use super::hoisted_links::HoistedLinks;
use super::link_read::LinkBase;
use super::lock_document::{EntryKey, LockDocument};
use super::lookup::EVERY_NAME;

/// # Lock Edges
///
/// The links a `pnpm-lock.yaml` declares.
#[derive(Debug)]
pub(super) struct LockEdges {
    /// The document that lists the importers.
    document: LockDocument,
    /// What pnpm hoists.
    pub(super) hoisted: HoistedLinks,
    /// The id of the lockfile's text.
    text: BlobId,
}

impl LockEdges {
    /// Reads the last document that lists importers, or `None` when the text
    /// is not a lockfile.
    pub(super) fn parse_edges(text: &str) -> Option<Self> {
        let options = serde_saphyr::options! { budget: None };
        serde_saphyr::from_multiple_with_options::<LockDocument>(text, options)
            .ok()?
            .into_iter()
            .rfind(|document| !document.importers.is_empty())
            .map(|document| Self {
                hoisted: HoistedLinks::from_document(&document),
                document,
                text: BlobId::hash_bytes(text.as_bytes()),
            })
    }

    /// The keys of the installed instances.
    pub(super) fn list_snapshots(&self) -> impl Iterator<Item = &str> {
        self.document.snapshots.keys().map(|key| key.0.as_str())
    }

    /// Whether the workspace has a package at `directory`.
    pub(super) fn has_importer(&self, directory: &str) -> bool {
        let key = EntryKey(directory.to_owned());
        self.document.importers.contains_key(&key)
    }

    /// The version `base` declares for `name`.
    pub(super) fn find_declared(
        &self,
        base: &LinkBase,
        name: &str,
    ) -> Option<&str> {
        let declared = self.document.list_declared(base).into_iter();
        declared
            .filter(|(declared, _)| *declared == name)
            .map(|(_, version)| version)
            .next()
    }

    /// Says what a lookup of `name` in `base` meets. A hoisted choice answers
    /// with the key of the instance, and the whole lockfile with the id of its
    /// text.
    pub(super) fn answer_lookup(
        &self,
        base: &LinkBase,
        name: &str,
    ) -> Option<String> {
        match base {
            LinkBase::WholeLockfile => Some(self.text.to_string()),
            LinkBase::HoistedChoice => {
                self.hoisted.find_choice(name).map(str::to_owned)
            }
            LinkBase::Importer(_)
            | LinkBase::Snapshot(_)
            | LinkBase::Hoisted => self.answer_declared(base, name),
        }
    }

    /// Joins the versions that `base` declares for `name`. Where pnpm may link
    /// what is not declared, in the root and the hoisted directory, it lists
    /// every instance of the name instead.
    fn answer_declared(&self, base: &LinkBase, name: &str) -> Option<String> {
        let prefix = name.strip_suffix(EVERY_NAME);
        let declared: Vec<String> = self
            .document
            .list_declared(base)
            .into_iter()
            .filter(|(other, _)| {
                prefix.map_or(*other == name, |start| other.starts_with(start))
            })
            .map(|(other, version)| format!("{other}={version}"))
            .collect();
        if declared.is_empty() && base.is_open() {
            let named = format!("{name}@");
            return self.join_instances(prefix.unwrap_or(&named));
        }
        (!declared.is_empty()).then(|| declared.join(" "))
    }

    /// Joins the keys of the installed instances that begin with `start`.
    fn join_instances(&self, start: &str) -> Option<String> {
        let keys = self.document.snapshots.range(EntryKey(start.to_owned())..);
        let found: Vec<&str> = keys
            .map(|(key, _)| key.0.as_str())
            .take_while(|key| key.starts_with(start))
            .collect();
        (!found.is_empty()).then(|| found.join(" "))
    }
}

#[cfg(test)]
mod lock_edges_tests;
