//! The links a task looked through, each with the lockfile's answer.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::installed_lock::InstalledLock;
use super::link_check::UnansweredLink;
use super::link_read::{LinkBase, LinkRead};
use super::lookup::LinkLookup;
use super::reads::LOCKFILE;
use super::resolution::PackageResolution;

/// What the lockfile says of the links a task looked through.
#[derive(Debug, Default)]
pub(super) struct RecordedLinks {
    /// The links with their answers.
    pub(super) links: BTreeSet<LinkRead>,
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

    /// Adds the whole lockfile when no recorded link leads to a package that
    /// the task loaded, or to an instance beside which it looked for another.
    /// The task found its path some other way, and any change of the lockfile
    /// can change that path. Without a lockfile nothing can answer for it.
    pub(super) fn with_unexplained(
        mut self,
        lock: Option<&InstalledLock>,
        loaded: &BTreeSet<PackageResolution>,
    ) -> Self {
        let targets: BTreeSet<String> =
            self.links.iter().flat_map(LinkRead::list_targets).collect();
        let packages: BTreeSet<PackageResolution> = targets
            .iter()
            .filter_map(|key| PackageResolution::from_lock_key(key))
            .collect();
        let is_led_beside = |link: &LinkRead| match &link.from {
            LinkBase::Snapshot(key) => targets.contains(key),
            _ => true,
        };
        let is_explained =
            loaded.is_subset(&packages) && self.links.iter().all(is_led_beside);
        match lock {
            _ if is_explained => {}
            Some(lock) => {
                self.links.insert(LinkRead::from_lockfile(&lock.edges));
            }
            None => self.unanswered.push(LOCKFILE.to_owned()),
        }
        self
    }
}
