//! This module holds the directories of a `GITHUB_PATH` file.

use std::path::PathBuf;

/// # Path File Directories
///
/// The directories of a `GITHUB_PATH` file, in order and without repeats.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PathFile(Vec<PathBuf>);

impl From<&str> for PathFile {
    /// Reads directories the way `ReadAllLines` does. A repeated directory
    /// moves to the end.
    fn from(text: &str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut directories: Vec<PathBuf> = Vec::new();
        for line in text.split(['\r', '\n']).filter(|line| !line.is_empty()) {
            directories.retain(|known| known.as_os_str() != line);
            directories.push(PathBuf::from(line));
        }
        Self(directories)
    }
}

impl PathFile {
    /// # Path Directories
    ///
    /// Returns every directory, in the order written.
    #[must_use]
    pub fn directory_paths(&self) -> &[PathBuf] {
        &self.0
    }
}

#[cfg(test)]
mod path_file_tests;
