//! The tracked files that a task listed through git's index.

use std::collections::BTreeMap;

use super::access::AccessLog;
use super::head::GitHead;
use super::paths::RepoPath;

impl AccessLog {
    /// Returns the log with a listing of every directory below which the task
    /// listed tracked files, holding the names git tracks there. A whole
    /// listing the task made itself stays. Without `head`, as when git cannot
    /// read the index, the log has an unseen part more.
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
                .chain(self.list_untouched())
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

    /// Lists the listings that the tracked names do not replace: all but those
    /// where the task only looked up names and git's index tells more.
    fn list_untouched(
        &self,
    ) -> impl Iterator<Item = (RepoPath, Vec<String>)> + '_ {
        self.listings
            .iter()
            .filter(|(path, _)| {
                !(self.searched.contains(*path) && self.has_indexed(path))
            })
            .map(|(path, names)| (path.clone(), names.clone()))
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
