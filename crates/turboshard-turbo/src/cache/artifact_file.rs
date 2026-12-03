//! One value file in an artifact of the cache.

use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::{CacheError, RemoteCache};

/// A value file inside the artifact stored under a hash.
pub(super) struct ArtifactFile<'a> {
    /// The cache it lives in.
    cache: &'a RemoteCache,
    /// The artifact's hash.
    hash: String,
    /// The file inside it.
    file: &'static str,
}

impl<'a> ArtifactFile<'a> {
    /// The `file` of the artifact stored under `hash` in `cache`.
    pub(super) const fn new(
        cache: &'a RemoteCache,
        hash: String,
        file: &'static str,
    ) -> Self {
        Self { cache, hash, file }
    }

    /// The artifact's directory below a root, under turbo's `.turbo`.
    fn artifact_directory(&self) -> String {
        format!(".turbo/turboshard/{}", self.hash)
    }

    /// Stages `text` below the staging directory and hands it to turbo's cache.
    pub(super) async fn store_text(
        &self,
        text: &str,
    ) -> Result<(), CacheError> {
        let staging = self.cache.staging.as_ref().ok_or_else(|| {
            CacheError::Stage("no staging directory was given".into())
        })?;
        let anchor = AbsoluteSystemPathBuf::try_from(staging.as_path())?;
        let relative = format!("{}/{}", self.artifact_directory(), self.file);
        let name = AnchoredSystemPathBuf::from_raw(&relative)?;
        tokio::fs::create_dir_all(staging.join(self.artifact_directory()))
            .await?;
        tokio::fs::write(staging.join(&relative), text).await?;
        self.cache
            .cache
            .put(anchor, self.hash.clone(), vec![name], 0)
            .await
            .map_err(|error| CacheError::from_cache(&error))
    }

    /// The text of the file, read from below the root.
    pub(super) async fn load_text(&self) -> Result<Option<String>, CacheError> {
        let root = &self.cache.root;
        let fetched = self
            .cache
            .cache
            .fetch(root, self.hash.as_ref())
            .await
            .map_err(|error| CacheError::from_cache(&error))?;
        if fetched.is_none() {
            return Ok(None);
        }
        let directory = root.as_std_path().join(self.artifact_directory());
        let text = tokio::fs::read_to_string(directory.join(self.file))
            .await
            .map_err(|error| CacheError::from_stage(&error));
        tokio::fs::remove_dir_all(directory).await.ok();
        text.map(Some)
    }
}
