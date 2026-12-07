//! This module unpacks a zipball into a staging directory and moves it into
//! place.

use std::io;
use std::path::Path;

use zip::read::root_dir_common_filter;

use super::zipball::RepoZipball;

/// A directory that an archive is unpacked into before it takes its place.
pub(super) struct UnpackStaging(tempfile::TempDir);

impl UnpackStaging {
    /// Creates a staging directory next to `dir`, which is removed unless it is
    /// published.
    pub(super) fn stage_beside(dir: &Path) -> io::Result<Self> {
        let parent = dir.parent().unwrap_or(dir);
        std::fs::create_dir_all(parent)?;
        tempfile::Builder::new()
            .prefix(".partial-")
            .tempdir_in(parent)
            .map(Self)
    }

    /// Unpacks the archive into the staging directory, dropping its one top
    /// directory.
    pub(super) fn extract_zipball(&self, zip: &RepoZipball) -> io::Result<()> {
        zip::ZipArchive::new(io::Cursor::new(zip.0.clone()))
            .and_then(|mut archive| {
                archive.extract_unwrapped_root_dir(
                    self.0.path(),
                    root_dir_common_filter,
                )
            })
            .map_err(io::Error::other)
    }

    /// Moves the staged files to `dir`, unless another run got there first.
    pub(super) fn publish_staged(self, dir: &Path) -> io::Result<()> {
        match std::fs::rename(self.0.path(), dir) {
            Ok(()) => {
                drop(self.0.keep());
                Ok(())
            }
            Err(_) if dir.is_dir() => Ok(()),
            Err(error) => Err(error),
        }
    }
}
