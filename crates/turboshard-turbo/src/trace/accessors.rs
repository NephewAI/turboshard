//! Reads a stored trace back as paths, which a later run compares with what
//! it would read.

use super::blob::BlobId;
use super::format::{FileRead, PathIndex, Trace};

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
        let listings = self.listings.iter();
        listings.filter_map(|listing| listing.resolve_names(self))
    }

    /// # Absent Paths
    ///
    /// Lists the repository paths the task probed and found missing.
    pub fn absent_paths(&self) -> impl Iterator<Item = &str> {
        self.absent.iter().filter_map(|path| self.find_path(*path))
    }

    /// # Hidden Paths
    ///
    /// Lists the paths the task listed that git ignores, and those it wrote.
    pub fn hidden_paths(&self) -> impl Iterator<Item = &str> {
        self.hidden.iter().filter_map(|path| self.find_path(*path))
    }

    /// # Executed Programs
    ///
    /// Lists the programs of the repository that the task ran.
    pub fn executed_programs(&self) -> impl Iterator<Item = &str> {
        self.executables
            .iter()
            .filter_map(|path| self.find_path(*path))
    }
}
