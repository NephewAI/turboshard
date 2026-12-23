//! Stores and reads the bundles of task traces as JSON artifacts in the remote
//! cache.

use serde::Serialize;

use super::RemoteCache;
use crate::TurboError;
use crate::trace::{BundleKey, StoredBundle};

/// The name of the value file inside each trace bundle artifact.
const BUNDLE_FILE: &str = "bundle.json";

impl RemoteCache {
    /// # Store Trace Bundle
    ///
    /// Stores a shard's bundle of traces as JSON under its key, the same way
    /// as a plan.
    pub async fn put_bundle(
        &self,
        at: &BundleKey,
        bundle: &impl Serialize,
    ) -> Result<(), TurboError> {
        let text = serde_json::to_string(bundle)?;
        self.put_json(at.derive_bundle_hash(), BUNDLE_FILE, text)
            .await
    }

    /// # Read Trace Bundle
    ///
    /// Reads the bundle stored under a key; `None` means the cache holds none.
    pub async fn read_bundle(
        &self,
        at: &BundleKey,
    ) -> Result<Option<StoredBundle>, TurboError> {
        let text = self
            .read_json(&at.derive_bundle_hash(), BUNDLE_FILE)
            .await?;
        Ok(text
            .map(|text| StoredBundle::decode_stored_bundle(&text))
            .transpose()?)
    }
}
