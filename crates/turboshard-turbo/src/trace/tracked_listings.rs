//! The tracked files that a task listed through git's index.

use std::collections::BTreeMap;

use super::access::AccessLog;
use super::head::GitHead;
use super::paths::RepoPath;

impl AccessLog {
    /// Returns the log with a listing of every directory below which the task
    /// listed tracked files, holding the names git tracks there; a listing the
    /// task made itself stays. Without `head`, as when git cannot read the
    /// index, the log has an unseen part more.
    pub(super) fn with_tracked_listings(&self, head: Option<&GitHead>) -> Self {
        if self.indexed.is_empty() {
            return self.clone();
        }
        let found = head.map(|head| self.list_tracked_below(head));
        Self {
            unseen: self.unseen.saturating_add(usize::from(found.is_none())),
            listings: found
                .into_iter()
                .flatten()
                .chain(self.listings.clone())
                .collect(),
            searched: self
                .searched
                .iter()
                .filter(|path| !self.has_indexed(path))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }

    /// Whether the task listed what git tracks in the directory.
    fn has_indexed(&self, directory: &RepoPath) -> bool {
        self.indexed.iter().any(|above| directory.is_within(above))
    }

    /// Lists the names `head` tracks in each of the directories and in what
    /// lies below them. A directory that holds none has an empty listing.
    fn list_tracked_below(
        &self,
        head: &GitHead,
    ) -> BTreeMap<RepoPath, Vec<String>> {
        let bare = self.indexed.iter().map(|path| (path.clone(), Vec::new()));
        let known = self
            .indexed
            .iter()
            .flat_map(|path| head.list_directories_below(path))
            .map(|(path, names)| {
                (path.clone(), names.iter().cloned().collect())
            });
        bare.chain(known).collect()
    }
}
