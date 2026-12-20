//! A head view held in memory.

use std::collections::{BTreeMap, BTreeSet};

use super::blob::BlobId;
use super::head::HeadView;
use super::ignored::join_child;
use super::paths::RepoPath;

/// # Memory Head
///
/// A head view held in memory, for tests and callers that already know the
/// tracked files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryHead {
    /// The text of each tracked file.
    files: BTreeMap<RepoPath, String>,
}

impl MemoryHead {
    /// # Add File
    ///
    /// Adds a tracked file with its text.
    #[must_use]
    pub fn with_file(mut self, path: &str, text: &str) -> Self {
        self.files
            .insert(RepoPath(path.to_owned()), text.to_owned());
        self
    }

    /// Hashes `text` as git does a blob.
    pub(crate) fn hash_text(text: &str) -> BlobId {
        BlobId::hash_bytes(text.as_bytes())
    }
}

impl HeadView for MemoryHead {
    fn find_blob(&self, path: &str) -> Option<BlobId> {
        self.files
            .get(&RepoPath(path.to_owned()))
            .map(|text| Self::hash_text(text))
    }

    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>> {
        let prefix = join_child(directory, "");
        let inside = self.files.keys().filter_map(|path| {
            if directory.is_empty() {
                Some(path.0.as_str())
            } else {
                path.0.strip_prefix(&prefix)
            }
        });
        let names: BTreeSet<String> = inside
            .filter_map(|rest| rest.split('/').next().map(str::to_owned))
            .collect();
        (!names.is_empty()).then_some(names)
    }

    fn read_text(&self, path: &str) -> Option<String> {
        self.files.get(&RepoPath(path.to_owned())).cloned()
    }
}

#[cfg(test)]
mod memory_head_tests;
