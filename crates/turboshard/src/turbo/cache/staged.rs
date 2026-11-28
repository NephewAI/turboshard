//! A value file staged for turbo's cache to pack.

use std::path::PathBuf;

use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::{CacheError, Staging};

/// A file below the staging directory, with the paths turbo wants for it.
pub(super) struct Staged {
    /// The staging directory.
    pub(super) anchor: AbsoluteSystemPathBuf,
    /// The file below it.
    pub(super) name: AnchoredSystemPathBuf,
    /// The directory it lives in.
    directory: PathBuf,
    /// The file's own path.
    path: PathBuf,
}

impl Staged {
    /// The `file` in `directory` below `staging`.
    pub(super) fn new(
        staging: &Staging,
        directory: &str,
        file: &str,
    ) -> Result<Self, CacheError> {
        let anchor = AbsoluteSystemPathBuf::try_from(staging.0.as_path())
            .map_err(|error| CacheError::stage(&error))?;
        let relative = format!("{directory}/{file}");
        let name = AnchoredSystemPathBuf::from_raw(&relative)
            .map_err(|error| CacheError::stage(&error))?;
        let directory = staging.0.join(directory);
        let path = directory.join(file);
        Ok(Self {
            anchor,
            name,
            directory,
            path,
        })
    }

    /// Writes `text`, making the directories it lives in.
    pub(super) async fn write(&self, text: &str) -> Result<(), CacheError> {
        tokio::fs::create_dir_all(&self.directory)
            .await
            .map_err(|error| CacheError::stage(&error))?;
        tokio::fs::write(&self.path, text)
            .await
            .map_err(|error| CacheError::stage(&error))
    }
}
