//! Unpacking a zipball through a staging directory.

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::actions::api::Zipball;

/// How much an archive may unpack to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Limits {
    /// Most bytes all files may hold together.
    pub(super) bytes: u64,
    /// Most entries the archive may list.
    pub(super) entries: usize,
}

impl Limits {
    /// What a repository's archive may hold.
    pub(super) const ARCHIVE: Self = Self {
        bytes: 1 << 30,
        entries: 100_000,
    };
}

/// A directory an archive is unpacked into before it takes its place.
pub(super) struct Staging(tempfile::TempDir);

impl Staging {
    /// A new staging directory next to `dir`, removed unless published.
    pub(super) fn beside(dir: &Path) -> io::Result<Self> {
        let parent = dir.parent().unwrap_or(dir);
        std::fs::create_dir_all(parent)?;
        tempfile::Builder::new()
            .prefix(".partial-")
            .tempdir_in(parent)
            .map(Self)
    }

    /// Unpacks the archive here, dropping its one top directory.
    pub(super) fn extract(
        &self,
        zip: &Zipball,
        limits: Limits,
    ) -> io::Result<()> {
        let mut archive = zip::ZipArchive::new(io::Cursor::new(zip.0.clone()))
            .map_err(io::Error::other)?;
        if archive.len() > limits.entries {
            return Err(io::Error::other("the archive lists too many entries"));
        }
        let mut left = limits.bytes;
        for index in 0..archive.len() {
            let mut entry =
                archive.by_index(index).map_err(io::Error::other)?;
            if let Some(relative) = Self::relative(&entry) {
                let wrote = self.write_entry(&mut entry, &relative, left)?;
                left = left.saturating_sub(wrote);
            }
        }
        Ok(())
    }

    /// An entry's path below the archive's top directory, if it has one.
    fn relative(entry: &zip::read::ZipFile<'_, impl Read>) -> Option<PathBuf> {
        let relative: PathBuf =
            entry.enclosed_name()?.components().skip(1).collect();
        (!relative.as_os_str().is_empty()).then_some(relative)
    }

    /// Moves the staged files to `dir`, unless another run got there first.
    pub(super) fn publish(self, dir: &Path) -> io::Result<()> {
        match std::fs::rename(self.0.path(), dir) {
            Ok(()) => {
                drop(self.0.keep());
                Ok(())
            }
            Err(_) if dir.is_dir() => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Writes one archive entry under the staging directory, within `left`.
    fn write_entry(
        &self,
        entry: &mut zip::read::ZipFile<'_, impl Read>,
        relative: &Path,
        left: u64,
    ) -> io::Result<u64> {
        let target = self.0.path().join(relative);
        if entry.is_dir() {
            return std::fs::create_dir_all(target).map(|()| 0);
        }
        std::fs::create_dir_all(target.parent().unwrap_or(self.0.path()))?;
        let mut file = std::fs::File::create(target)?;
        let wrote =
            io::copy(&mut entry.take(left.saturating_add(1)), &mut file)?;
        if wrote > left {
            return Err(io::Error::other("the archive unpacks too large"));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = entry.unix_mode().unwrap_or(0o644) & 0o777;
            file.set_permissions(std::fs::Permissions::from_mode(mode))?;
        }
        Ok(wrote)
    }
}
