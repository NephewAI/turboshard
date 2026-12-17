//! Splits a batch's report back per member and decides whether it can be
//! trusted.

use std::collections::BTreeMap;
use std::path::Path;

use turboshard_plan::TaskKey;

use super::report::ReportEntry;

/// The entries of a report by the member that owns them.
pub(super) type EntriesByMember = BTreeMap<TaskKey, Vec<ReportEntry>>;

/// The package directory of each member of one batch, which says whose a file
/// is.
#[derive(Debug, Clone)]
pub(crate) struct MemberDirs {
    /// The repository root, which an absolute path in a report starts with.
    root: String,
    /// Each member with its directory relative to the root.
    dirs: Vec<(TaskKey, String)>,
}

impl MemberDirs {
    /// Creates the directories of the members under `root`.
    pub(crate) fn new(root: String, dirs: Vec<(TaskKey, String)>) -> Self {
        Self { root, dirs }
    }

    /// Lists the members' directories, in order.
    pub(crate) fn list_dirs(&self) -> Vec<String> {
        self.dirs.iter().map(|(_, dir)| dir.clone()).collect()
    }

    /// Gives the member whose directory is the longest prefix of `path`, by
    /// whole path components; `None` when no directory holds the file.
    pub(crate) fn attribute_path(&self, path: &str) -> Option<&TaskKey> {
        let relative = path
            .strip_prefix(&self.root)
            .map_or(path, |rest| rest.trim_start_matches('/'));
        let relative = Path::new(relative);
        self.dirs
            .iter()
            .filter(|(_, dir)| relative.starts_with(dir))
            .max_by_key(|(_, dir)| Path::new(dir).components().count())
            .map(|(task, _)| task)
    }

    /// Groups `entries` by the member each belongs to, with an empty list for
    /// a member with none; the first path that belongs to no member when there
    /// is one.
    pub(crate) fn group_entries(
        &self,
        entries: Vec<ReportEntry>,
    ) -> Result<EntriesByMember, String> {
        let empty =
            self.dirs.iter().map(|(task, _)| (task.clone(), Vec::new()));
        let mut grouped: EntriesByMember = empty.collect();
        entries.into_iter().try_for_each(|entry| {
            let owner = self
                .attribute_path(&entry.path)
                .ok_or_else(|| entry.path.clone())?
                .clone();
            grouped.entry(owner).or_default().push(entry);
            Ok::<(), String>(())
        })?;
        Ok(grouped)
    }
}

/// What one member's stand-in does once its batch ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MemberOutcome {
    /// Whether the member failed.
    pub(crate) failed: bool,
    /// The member's entries, one per line, which its stand-in prints.
    pub(crate) log: String,
}
