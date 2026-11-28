//! One value file in an artifact of the cache.

use super::staged::Staged;
use super::{ArtifactHash, CacheError, RemoteCache, Staging, Stored};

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
    /// The artifact's directory below a root, under turbo's `.turbo`.
    fn directory(&self) -> String {
        format!(".turbo/turboshard/{}", self.hash)
    }

    /// The staging directory.
    fn staging(&self) -> Result<&Staging, CacheError> {
        self.cache.staging.as_ref().ok_or_else(|| {
            CacheError::Stage("no staging directory was given".into())
        })
    }

    /// Stages `text` and hands it to turbo's cache, warning on failure.
    pub(super) async fn store(
        &self,
        text: Result<String, CacheError>,
    ) -> Stored {
        match self.put(text).await {
            Ok(()) => Stored::Queued,
            Err(error) => {
                let file = self.file;
                tracing::warn!(
                    "couldn't store {file} in the remote cache: {error}"
                );
                Stored::Warned
            }
        }
    }

    /// The fallible half of [`Self::store`].
    async fn put(
        &self,
        text: Result<String, CacheError>,
    ) -> Result<(), CacheError> {
        let staged =
            Staged::new(self.staging()?, &self.directory(), self.file)?;
        staged.write(&text?).await?;
        self.cache
            .cache
            .put(staged.anchor, self.hash.to_string(), vec![staged.name], 0)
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
        let directory = root.as_std_path().join(self.directory());
        let text = tokio::fs::read_to_string(directory.join(self.file))
            .await
            .map_err(|error| CacheError::stage(&error));
        tokio::fs::remove_dir_all(directory).await.ok();
        text.map(Some)
    }
}
