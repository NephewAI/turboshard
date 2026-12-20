//! The repository as the current commit holds it, which a stored trace is
//! matched against.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::blob::BlobId;
use super::ignored::join_child;

/// The mode git gives a submodule entry, which holds no blob.
const SUBMODULE_MODE: &str = "160000";

/// # Head View
///
/// What the current commit holds: the blob id of each tracked file, the names
/// in each directory and the text of a file. A trace matches the commit when
/// this view agrees with what the task read. Nothing here reads the working
/// tree, which a plan job does not install.
pub trait HeadView {
    /// Finds the blob id of the tracked file at `path`.
    fn find_blob(&self, path: &str) -> Option<BlobId>;

    /// Lists the names directly inside the directory `directory`, or `None`
    /// when the commit has no such directory; the root is the empty string.
    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>>;

    /// Reads the content of the tracked file at `path`.
    fn read_text(&self, path: &str) -> Option<Vec<u8>>;
}

/// # Git Head
///
/// The tracked files of a repository, read from git's index in one call, and
/// the objects git holds for them.
#[derive(Debug, Clone)]
pub struct GitHead {
    /// The repository root.
    root: PathBuf,
    /// The blob id of each tracked path.
    blobs: BTreeMap<String, BlobId>,
    /// The names inside each directory that holds a tracked path.
    directories: BTreeMap<String, BTreeSet<String>>,
}

impl GitHead {
    /// # Read Git Head
    ///
    /// Reads the index of the repository at `root`.
    pub fn read_index(root: &Path) -> std::io::Result<Self> {
        let output = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["ls-files", "-s", "-z"])
            .output()?;
        if !output.status.success() {
            return Err(std::io::Error::other("git ls-files failed"));
        }
        let blobs: BTreeMap<String, BlobId> = output
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                let text = std::str::from_utf8(entry).ok()?;
                let (meta, path) = text.split_once('\t')?;
                let mut fields = meta.split(' ');
                let (mode, sha, stage) =
                    (fields.next()?, fields.next()?, fields.next()?);
                (stage == "0" && mode != SUBMODULE_MODE)
                    .then(|| Some((path.to_owned(), BlobId::from_hex(sha)?)))
                    .flatten()
            })
            .collect();
        Ok(Self {
            root: root.to_path_buf(),
            directories: Self::index_directories(blobs.keys()),
            blobs,
        })
    }

    /// Builds the names inside each directory from the tracked paths.
    fn index_directories<'a>(
        paths: impl Iterator<Item = &'a String>,
    ) -> BTreeMap<String, BTreeSet<String>> {
        paths.fold(BTreeMap::new(), |mut found, path| {
            let parts: Vec<&str> = path.split('/').collect();
            (0..parts.len()).for_each(|at| {
                let directory = parts.get(..at).unwrap_or_default().join("/");
                if let Some(name) = parts.get(at) {
                    found
                        .entry(directory)
                        .or_insert_with(BTreeSet::new)
                        .insert((*name).to_owned());
                }
            });
            found
        })
    }
}

impl HeadView for GitHead {
    fn find_blob(&self, path: &str) -> Option<BlobId> {
        self.blobs.get(path).cloned()
    }

    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>> {
        self.directories.get(directory).cloned()
    }

    fn read_text(&self, path: &str) -> Option<Vec<u8>> {
        let blob = self.blobs.get(path)?;
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["cat-file", "blob", &blob.to_string()])
            .output()
            .ok()?;
        output.status.success().then_some(output.stdout)
    }
}

/// # Memory Head
///
/// A head view held in memory, for tests and callers that already know the
/// tracked files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MemoryHead {
    /// The text of each tracked file.
    files: BTreeMap<String, Vec<u8>>,
}

impl MemoryHead {
    /// # Add File
    ///
    /// Adds a tracked file with its text.
    #[must_use]
    pub fn with_file(mut self, path: &str, text: &[u8]) -> Self {
        self.files.insert(path.to_owned(), text.to_vec());
        self
    }

    /// Hashes `text` as git does a blob.
    pub(crate) fn hash_text(text: &[u8]) -> BlobId {
        BlobId::hash_bytes(text)
    }
}

impl HeadView for MemoryHead {
    fn find_blob(&self, path: &str) -> Option<BlobId> {
        self.files.get(path).map(|text| Self::hash_text(text))
    }

    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>> {
        let prefix = join_child(directory, "");
        let inside = self.files.keys().filter_map(|path| {
            if directory.is_empty() {
                Some(path.as_str())
            } else {
                path.strip_prefix(&prefix)
            }
        });
        let names: BTreeSet<String> = inside
            .filter_map(|rest| rest.split('/').next().map(str::to_owned))
            .collect();
        (!names.is_empty()).then_some(names)
    }

    fn read_text(&self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).cloned()
    }
}

#[cfg(test)]
mod head_tests;
