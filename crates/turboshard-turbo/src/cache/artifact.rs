//! A single value file inside a cache artifact, with the code that stores and
//! loads its text.

use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::RemoteCache;
use crate::TurboError;

/// A value file inside the cache artifact that is stored under a hash.
pub(super) struct ArtifactFile<'a> {
    /// The remote cache that holds the artifact.
    cache: &'a RemoteCache,
    /// The hash that the artifact is stored under.
    hash: String,
    /// The name of the file inside the artifact.
    file: &'static str,
}

impl<'a> ArtifactFile<'a> {
    /// Refers to the `file` of the artifact stored under `hash` in `cache`.
    pub(super) const fn new(
        cache: &'a RemoteCache,
        hash: String,
        file: &'static str,
    ) -> Self {
        Self { cache, hash, file }
    }

    /// Returns the artifact's directory below a root, under turbo's `.turbo`
    /// directory.
    fn artifact_directory(&self) -> String {
        format!(".turbo/turboshard/{}", self.hash)
    }

    /// Writes `text` below the staging directory and hands it to turbo's cache
    /// as an artifact.
    pub(super) async fn store_text(
        &self,
        text: &str,
    ) -> Result<(), TurboError> {
        let staging = &self.cache.staging;
        let anchor = AbsoluteSystemPathBuf::try_from(staging.as_path())?;
        let relative = format!("{}/{}", self.artifact_directory(), self.file);
        let name = AnchoredSystemPathBuf::from_raw(&relative)?;
        tokio::fs::create_dir_all(staging.join(self.artifact_directory()))
            .await?;
        tokio::fs::write(staging.join(&relative), text).await?;
        self.cache
            .cache
            .put(anchor, self.hash.clone(), vec![name], 0)
            .await?;
        Ok(())
    }

    /// Fetches the artifact and reads the file's text from below the root;
    /// returns `None` when the cache has no such artifact.
    pub(super) async fn load_text(&self) -> Result<Option<String>, TurboError> {
        let root = &self.cache.root;
        let fetched = self.cache.cache.fetch(root, self.hash.as_ref()).await?;
        if fetched.is_none() {
            return Ok(None);
        }
        let directory = root.as_std_path().join(self.artifact_directory());
        let text = tokio::fs::read_to_string(directory.join(self.file))
            .await
            .map_err(TurboError::from);
        tokio::fs::remove_dir_all(directory).await.ok();
        text.map(Some)
    }
}
