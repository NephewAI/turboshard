//! Stores and reads the plan, and the task traces, as JSON artifacts in the
//! remote cache.

use serde::{Serialize, de::DeserializeOwned};
use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::{RemoteCache, RunKey};
use crate::TurboError;
use crate::trace::{BundleKey, StoredBundle};

/// The name of the value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";
/// The name of the value file inside each trace bundle artifact.
const BUNDLE_FILE: &str = "bundle.json";

/// Returns the directory of the artifact stored under `hash`, below a root,
/// under turbo's `.turbo` directory.
fn format_artifact_directory(hash: &str) -> String {
    format!(".turbo/turboshard/{hash}")
}

impl RemoteCache {
    /// # Store Plan
    ///
    /// Stores this attempt's plan as JSON, so that the run job, a deferring run
    /// and later duration weights can read it. It writes the file below the
    /// staging directory and hands it to turbo's cache as an artifact.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Result<(), TurboError> {
        let text = serde_json::to_string(plan)?;
        self.put_json(at.derive_plan_hash(), PLAN_FILE, text).await
    }

    /// # Read Plan
    ///
    /// Reads the plan that a run attempt stored; `None` means the cache holds
    /// no plan for it.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, TurboError> {
        let text = self.read_json(&at.derive_plan_hash(), PLAN_FILE).await?;
        Ok(text.map(|text| serde_json::from_str(&text)).transpose()?)
    }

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

    /// Writes `text` as the one file of an artifact under `hash`, below the
    /// staging directory, and hands it to turbo's cache.
    async fn put_json(
        &self,
        hash: String,
        file: &str,
        text: String,
    ) -> Result<(), TurboError> {
        let directory = format_artifact_directory(&hash);
        let relative = format!("{directory}/{file}");
        let anchor = AbsoluteSystemPathBuf::try_from(self.staging.as_path())?;
        let name = AnchoredSystemPathBuf::from_raw(&relative)?;
        tokio::fs::create_dir_all(self.staging.join(&directory)).await?;
        tokio::fs::write(self.staging.join(&relative), text).await?;
        self.cache.put(anchor, hash, vec![name], 0).await?;
        Ok(())
    }

    /// Fetches the artifact under `hash` and reads its one file; `None` means
    /// the cache holds no such artifact.
    async fn read_json(
        &self,
        hash: &str,
        file: &str,
    ) -> Result<Option<String>, TurboError> {
        let fetched = self.cache.fetch(&self.root, hash).await?;
        if fetched.is_none() {
            return Ok(None);
        }
        let directory = self
            .root
            .as_std_path()
            .join(format_artifact_directory(hash));
        let text = tokio::fs::read_to_string(directory.join(file))
            .await
            .map_err(TurboError::from);
        tokio::fs::remove_dir_all(directory).await.ok();
        Ok(Some(text?))
    }
}
