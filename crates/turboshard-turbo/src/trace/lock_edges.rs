//! What a pnpm lockfile says each link leads to.

use super::blob::BlobId;
use super::format::Trace;
use super::link_read::LinkBase;
use super::lock_document::{EntryKey, LockDocument};
use super::lookup::EVERY_NAME;
use super::miss::{MissKind, TraceMiss};

/// # Lock Edges
///
/// The links a `pnpm-lock.yaml` declares.
#[derive(Debug)]
pub(super) struct LockEdges {
    /// The document that lists the importers.
    document: LockDocument,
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

    /// Says what a lookup of `name` in `base` meets: the declared version or
    /// versions. Where pnpm may link what is not declared, in the root and the
    /// hoisted directory, it lists every instance of the name instead. The
    /// whole lockfile answers with the id of its text.
    pub(super) fn answer_lookup(
        &self,
        base: &LinkBase,
        name: &str,
    ) -> Option<String> {
        if *base == LinkBase::WholeLockfile {
            return Some(self.text.to_string());
        }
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

    /// Fails on a recorded link that the lockfile now answers otherwise.
    pub(super) fn check_links(&self, trace: &Trace) -> Result<(), TraceMiss> {
        trace.links.iter().try_for_each(|link| {
            let now = self.answer_lookup(&link.from, &link.name);
            (now == link.answer)
                .then_some(())
                .ok_or_else(|| TraceMiss::about(MissKind::Lockfile, &link.name))
        })
    }
}

#[cfg(test)]
mod lock_edges_tests;
