//! What a pnpm lockfile says each link leads to.

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::format::Trace;
use super::lock_document::LockDocument;
use super::miss::{MissKind, TraceMiss};

/// What ends the name of a lookup that stands for many.
const EVERY_NAME: char = '*';

/// # Link Base
///
/// The `node_modules` directory a recorded link lies in, named so that
/// another commit's lockfile can answer for it.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
pub enum LinkBase {
    /// The one of this repository-relative directory, empty for the root.
    Importer(String),
    /// The one beside the package of this snapshot key.
    Snapshot(String),
    /// The one pnpm hoists packages into.
    Hoisted,
}

/// # Link Read
///
/// A link the task looked for, with what the lockfile said of it then.
#[derive(
    Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TypeGenerator,
)]
pub struct LinkRead {
    /// Where the task looked.
    pub from: LinkBase,
    /// The name it looked for, `*` for all, or `@scope/*` for a scope.
    pub name: String,
    /// The lockfile's answer, or `None` when nothing is declared there.
    pub answer: Option<String>,
}

/// # Lock Edges
///
/// The links a `pnpm-lock.yaml` declares.
#[derive(Debug, Default)]
pub(super) struct LockEdges(LockDocument);

impl LockEdges {
    /// Reads the last document that lists importers, or `None` when the text
    /// is not a lockfile.
    pub(super) fn parse_edges(text: &str) -> Option<Self> {
        let options = serde_saphyr::options! { budget: None };
        serde_saphyr::from_multiple_with_options::<LockDocument>(text, options)
            .ok()?
            .into_iter()
            .rfind(|document| !document.importers.is_empty())
            .map(Self)
    }

    /// The keys of the installed instances.
    pub(super) fn list_snapshots(&self) -> impl Iterator<Item = &str> {
        self.0.snapshots.keys().map(|key| key.0.as_str())
    }

    /// The version `base` declares for `name`.
    pub(super) fn find_declared(
        &self,
        base: &LinkBase,
        name: &str,
    ) -> Option<&str> {
        let declared = self.0.list_declared(base).into_iter();
        declared
            .filter(|(declared, _)| *declared == name)
            .map(|(_, version)| version)
            .next()
    }

    /// Says what a lookup of `name` in `base` meets: the declared version or
    /// versions. Where pnpm may link what is not declared, in the root and the
    /// hoisted directory, it lists every instance of the name instead.
    pub(super) fn answer_lookup(
        &self,
        base: &LinkBase,
        name: &str,
    ) -> Option<String> {
        let prefix = name.strip_suffix(EVERY_NAME);
        let wanted = |other: &str| {
            prefix.map_or(other == name, |start| other.starts_with(start))
        };
        let declared: Vec<String> = self
            .0
            .list_declared(base)
            .into_iter()
            .filter(|(other, _)| wanted(other))
            .map(|(other, version)| format!("{other}={version}"))
            .collect();
        let open = matches!(base, LinkBase::Hoisted)
            || *base == LinkBase::Importer(String::new());
        if declared.is_empty() && open {
            return self.join_instances(wanted);
        }
        (!declared.is_empty()).then(|| declared.join(" "))
    }

    /// Joins the keys of the instances whose package name `wanted` accepts.
    fn join_instances(&self, wanted: impl Fn(&str) -> bool) -> Option<String> {
        let found: Vec<&str> = self
            .list_snapshots()
            .filter(|key| {
                let bare = key.split_once('(').map_or(*key, |parts| parts.0);
                bare.rsplit_once('@').is_some_and(|(name, _)| wanted(name))
            })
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
