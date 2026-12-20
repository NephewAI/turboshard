//! The repository as the current commit holds it, which a stored trace is
//! matched against.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::Command;

use super::blob::BlobId;
use super::paths::RepoPath;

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
    fn read_text(&self, path: &str) -> Option<String>;
}

/// One line of `git ls-files -s -z`: a tracked file and its blob id.
struct IndexEntry {
    /// The tracked path.
    path: RepoPath,
    /// The blob id of the file at the index.
    blob: BlobId,
}

impl IndexEntry {
    /// Reads an entry of stage 0 that is no submodule.
    fn parse_entry(entry: &[u8]) -> Option<Self> {
        let text = std::str::from_utf8(entry).ok()?;
        let (meta, path) = text.split_once('\t')?;
        let mut fields = meta.split(' ');
        let (mode, sha, stage) =
            (fields.next()?, fields.next()?, fields.next()?);
        let plain =
            stage.parse::<u8>().ok() == Some(0) && mode != SUBMODULE_MODE;
        let blob = BlobId::from_hex(sha).filter(|_| plain)?;
        Some(Self {
            path: RepoPath(path.to_owned()),
            blob,
        })
    }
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
    blobs: BTreeMap<RepoPath, BlobId>,
    /// The names inside each directory that holds a tracked path.
    directories: BTreeMap<RepoPath, BTreeSet<String>>,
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
        let blobs: BTreeMap<RepoPath, BlobId> = output
            .stdout
            .split(|byte| *byte == 0)
            .filter_map(IndexEntry::parse_entry)
            .map(|entry| (entry.path, entry.blob))
            .collect();
        Ok(Self {
            root: root.to_path_buf(),
            directories: Self::index_directories(blobs.keys()),
            blobs,
        })
    }

    /// Builds the names inside each directory from the tracked paths.
    fn index_directories<'a>(
        paths: impl Iterator<Item = &'a RepoPath>,
    ) -> BTreeMap<RepoPath, BTreeSet<String>> {
        paths.fold(BTreeMap::new(), |mut found, path| {
            let parts: Vec<&str> = path.0.split('/').collect();
            (0..parts.len()).for_each(|at| {
                let directory = parts.get(..at).unwrap_or_default().join("/");
                if let Some(name) = parts.get(at) {
                    found
                        .entry(RepoPath(directory))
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
        self.blobs.get(&RepoPath(path.to_owned())).cloned()
    }

    fn list_names(&self, directory: &str) -> Option<BTreeSet<String>> {
        self.directories
            .get(&RepoPath(directory.to_owned()))
            .cloned()
    }

    fn read_text(&self, path: &str) -> Option<String> {
        let blob = self.blobs.get(&RepoPath(path.to_owned()))?;
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args(["cat-file", "blob", &blob.to_string()])
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8(output.stdout).ok())
            .flatten()
    }
}

#[cfg(test)]
mod head_tests;
