//! One value file in an artifact of the cache.

use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::{ArtifactHash, CacheError, RemoteCache};

/// A value file inside the artifact stored under a hash.
pub(super) struct Artifact<'a> {
    /// The cache it lives in.
    pub(super) cache: &'a RemoteCache,
    /// The artifact's hash.
    pub(super) hash: ArtifactHash,
    /// The file inside it.
    pub(super) file: &'static str,
}

impl Artifact<'_> {
    /// The file's path below a root, under turbo's `.turbo`.
    fn relative_path(&self) -> String {
        format!(".turbo/turboshard/{}/{}", self.hash, self.file)
    }

    /// Stages `text` below the staging directory and hands it to turbo's cache.
    pub(super) async fn store(&self, text: &str) -> Result<(), CacheError> {
        let staging = self.cache.staging.as_ref().ok_or_else(|| {
            CacheError::Stage("no staging directory was given".into())
        })?;
        let anchor = AbsoluteSystemPathBuf::try_from(staging.as_path())?;
        let relative = self.relative_path();
        let name = AnchoredSystemPathBuf::from_raw(&relative)?;
        let path = staging.join(&relative);
        if let Some(directory) = path.parent() {
            tokio::fs::create_dir_all(directory).await?;
        }
        tokio::fs::write(&path, text).await?;
        self.cache
            .cache
            .put(anchor, self.hash.to_string(), vec![name], 0)
            .await
            .map_err(|error| CacheError::cache(&error))
    }

    /// The text of the file, read from below the root.
    pub(super) async fn load(&self) -> Result<Option<String>, CacheError> {
        let root = &self.cache.root;
        let fetched = self
            .cache
            .cache
            .fetch(root, self.hash.as_ref())
            .await
            .map_err(|error| CacheError::cache(&error))?;
        if fetched.is_none() {
            return Ok(None);
        }
        let path = root.as_std_path().join(self.relative_path());
        let text = tokio::fs::read_to_string(&path)
            .await
            .map_err(|error| CacheError::stage(&error));
        if let Some(directory) = path.parent() {
            tokio::fs::remove_dir_all(directory).await.ok();
        }
        text.map(Some)
    }
}
