//! Reads a stored trace back as paths, which a later run compares with what
//! it would read.

use super::blob::BlobId;
use super::format::{
    DirectoryListing, FileRead, ManifestRead, PathIndex, Trace,
};
use super::manifest::ManifestFingerprint;

impl Trace {
    /// # Find Interned Path
    ///
    /// Returns the path that `index` stands for, or `None` when the trace's
    /// table has no such entry.
    #[must_use]
    pub fn find_path(&self, index: PathIndex) -> Option<&str> {
        self.paths.get(index.to_position()?).map(String::as_str)
    }

    /// # Read Files
    ///
    /// Lists the repository files the task read with their blob ids, skipping
    /// any entry whose path the table lacks.
    pub fn read_files(&self) -> impl Iterator<Item = (&str, &BlobId)> {
        self.reads.iter().filter_map(|FileRead(path, blob)| {
            Some((self.find_path(*path)?, blob))
        })
    }

    /// # Listed Directories
    ///
    /// Lists the directories the task listed with the names each held.
    pub fn listed_directories(
        &self,
    ) -> impl Iterator<Item = (&str, Vec<&str>)> {
        self.listings
            .iter()
            .filter_map(|DirectoryListing(path, names)| {
                let names =
                    names.iter().filter_map(|name| self.find_path(*name));
                Some((self.find_path(*path)?, names.collect()))
            })
    }

    /// # Absent Paths
    ///
    /// Lists the repository paths the task probed and found missing.
    pub fn absent_paths(&self) -> impl Iterator<Item = &str> {
        self.absent.iter().filter_map(|path| self.find_path(*path))
    }

    /// # Executed Programs
    ///
    /// Lists the programs the task ran.
    pub fn executed_programs(&self) -> impl Iterator<Item = &str> {
        self.executables
            .iter()
            .filter_map(|path| self.find_path(*path))
    }

    /// # Outside Paths
    ///
    /// Lists the paths outside the repository that the task touched.
    pub fn outside_paths(&self) -> impl Iterator<Item = &str> {
        self.outside.iter().filter_map(|path| self.find_path(*path))
    }
}

impl Trace {
    /// # Find Manifest Fingerprint
    ///
    /// Returns the fingerprint recorded for the `package.json` at `path`.
    #[must_use]
    pub fn find_manifest(&self, path: &str) -> Option<&ManifestFingerprint> {
        self.manifests.iter().find_map(|ManifestRead(at, print)| {
            (self.find_path(*at)? == path).then_some(print)
        })
    }
}
