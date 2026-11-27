//! Unpacking a zipball through a staging directory.

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::actions::api::Zipball;

/// A directory an archive is unpacked into before it takes its place.
pub(super) struct Staging(PathBuf);

impl Staging {
    /// The staging directory next to `dir`.
    pub(super) fn beside(dir: &Path) -> Self {
        Self(dir.with_extension(format!("partial-{}", std::process::id())))
    }

    /// Unpacks the archive here, dropping its one top directory.
    pub(super) fn extract(&self, zip: &Zipball) -> io::Result<()> {
        std::fs::remove_dir_all(&self.0).ok();
        let mut archive = zip::ZipArchive::new(io::Cursor::new(zip.0.clone()))
            .map_err(io::Error::other)?;
        for index in 0..archive.len() {
            let mut entry =
                archive.by_index(index).map_err(io::Error::other)?;
            if let Some(relative) = Self::relative(&entry) {
                self.write_entry(&mut entry, &relative)?;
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
    pub(super) fn publish(&self, dir: &Path) -> io::Result<()> {
        std::fs::create_dir_all(&self.0)?;
        match std::fs::rename(&self.0, dir) {
            Ok(()) => Ok(()),
            Err(_) if dir.is_dir() => std::fs::remove_dir_all(&self.0),
            Err(error) => Err(error),
        }
    }

    /// Writes one archive entry under the staging directory.
    fn write_entry(
        &self,
        entry: &mut zip::read::ZipFile<'_, impl Read>,
        relative: &Path,
    ) -> io::Result<()> {
        let target = self.0.join(relative);
        if entry.is_dir() {
            return std::fs::create_dir_all(target);
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = std::fs::File::create(target)?;
        io::copy(entry, &mut file)?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(mode))?;
        }
        Ok(())
    }
}
