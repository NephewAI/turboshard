//! The trace bundles stored as entries of the GitHub Actions cache.

use eyre::WrapErr as _;
use serde::Serialize;
use turboshard_turbo::{BundleKey, StoredBundle};

use super::ActionsPlanCache;

impl ActionsPlanCache {
    /// Names the cache entry of a shard's bundle of traces.
    fn name_bundle_entry(key: &BundleKey) -> String {
        format!("turboshard-traces-{}", key.derive_bundle_hash())
    }

    /// Stores a shard's bundle under its key's entry.
    pub(crate) async fn put_bundle(
        &self,
        key: &BundleKey,
        bundle: &impl Serialize,
    ) -> eyre::Result<()> {
        let text = serde_json::to_string(bundle)?;
        self.write_entry(&Self::name_bundle_entry(key), text.into_bytes())
            .await
            .wrap_err("the cache service refused the trace bundle")
    }

    /// Reads the bundle stored under a key; `None` means the cache holds none.
    pub(crate) async fn read_bundle(
        &self,
        key: &BundleKey,
    ) -> eyre::Result<Option<StoredBundle>> {
        let read = self.read_entry(&Self::name_bundle_entry(key)).await?;
        let text = read.map(String::from_utf8).transpose()?;
        Ok(text
            .map(|text| StoredBundle::decode_stored_bundle(&text))
            .transpose()?)
    }
}
