//! Stores and reads the plan as a JSON artifact in the remote cache.

use serde::{Serialize, de::DeserializeOwned};
use turbopath::{AbsoluteSystemPathBuf, AnchoredSystemPathBuf};

use super::{RemoteCache, RunKey};
use crate::TurboError;

/// The name of the value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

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
        let hash = at.derive_plan_hash();
        let directory = format_artifact_directory(&hash);
        let relative = format!("{directory}/{PLAN_FILE}");
        let anchor = AbsoluteSystemPathBuf::try_from(self.staging.as_path())?;
        let name = AnchoredSystemPathBuf::from_raw(&relative)?;
        tokio::fs::create_dir_all(self.staging.join(&directory)).await?;
        tokio::fs::write(self.staging.join(&relative), text).await?;
        self.cache.put(anchor, hash, vec![name], 0).await?;
        Ok(())
    }

    /// # Read Plan
    ///
    /// Reads the plan that a run attempt stored; `None` means the cache holds
    /// no plan for it.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, TurboError> {
        let hash = at.derive_plan_hash();
        let fetched = self.cache.fetch(&self.root, hash.as_ref()).await?;
        if fetched.is_none() {
            return Ok(None);
        }
        let directory = self
            .root
            .as_std_path()
            .join(format_artifact_directory(&hash));
        let text = tokio::fs::read_to_string(directory.join(PLAN_FILE))
            .await
            .map_err(TurboError::from);
        tokio::fs::remove_dir_all(directory).await.ok();
        Ok(Some(serde_json::from_str(&text?)?))
    }
}
