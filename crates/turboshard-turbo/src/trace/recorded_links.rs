//! The links a task looked through, each with the lockfile's answer.

use std::collections::BTreeMap;
use std::path::Path;

use super::link_check::{InstalledLock, UnansweredLink};
use super::lock_edges::LinkRead;
use super::lookup::LinkLookup;

/// What the lockfile says of the links a task looked through.
#[derive(Debug, Default)]
pub(super) struct RecordedLinks {
    /// The links with their answers.
    pub(super) links: Vec<LinkRead>,
    /// The paths of the links it cannot answer for.
    pub(super) unanswered: Vec<String>,
}

impl RecordedLinks {
    /// Records each look of `looks` against the lockfile; without one, none
    /// can be answered.
    pub(super) fn record_links(
        lock: Option<&InstalledLock>,
        root: &Path,
        looks: &BTreeMap<LinkLookup, bool>,
    ) -> Self {
        looks
            .iter()
            .fold(Self::default(), |mut recorded, (lookup, listed)| {
                let found = lock
                    .ok_or_else(|| UnansweredLink(lookup.to_link_path()))
                    .and_then(|lock| lock.record_lookup(root, lookup, *listed));
                match found {
                    Ok(link) => recorded.links.extend(link),
                    Err(UnansweredLink(path)) => recorded.unanswered.push(path),
                }
                recorded
            })
    }
}
