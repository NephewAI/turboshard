//! Stores and reads the plan and the failed task lists as JSON artifacts in the
//! remote cache.

use serde::{Serialize, de::DeserializeOwned};
use turboshard_plan::ShardName;

use super::artifact::ArtifactFile;
use super::{FailedRecord, RemoteCache, RunKey};
use crate::TurboError;

/// The name of the value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

/// The name of the value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.json";

impl RemoteCache {
    /// # Store Plan
    ///
    /// Stores this attempt's plan as JSON, so that the run job, a deferring run
    /// and later duration weights can read it.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Result<(), TurboError> {
        self.put_value(at.derive_plan_hash(), PLAN_FILE, plan).await
    }

    /// # Read Plan
    ///
    /// Reads the plan that a run attempt stored; `None` means the cache holds
    /// no plan for it.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, TurboError> {
        self.read_value(at.derive_plan_hash(), PLAN_FILE).await
    }

    /// # Store Failed Tasks
    ///
    /// Stores one shard's failed tasks as JSON, so that the gate job and a
    /// deferring run can read them.
    pub async fn put_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
        failed: &[FailedRecord],
    ) -> Result<(), TurboError> {
        self.put_value(at.derive_failed_hash(shard), FAILED_FILE, failed)
            .await
    }

    /// # Read Failed Tasks
    ///
    /// Reads one shard's failed tasks; `None` means the shard stored none.
    pub async fn read_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
    ) -> Result<Option<Vec<FailedRecord>>, TurboError> {
        self.read_value(at.derive_failed_hash(shard), FAILED_FILE)
            .await
    }

    /// Stores `value` as JSON in the `file` of the artifact under `hash`.
    async fn put_value<Value: Serialize + Sync + ?Sized>(
        &self,
        hash: String,
        file: &'static str,
        value: &Value,
    ) -> Result<(), TurboError> {
        let text = serde_json::to_string(value)?;
        ArtifactFile::new(self, hash, file).store_text(&text).await
    }

    /// Reads the JSON value in the `file` of the artifact under `hash`, if
    /// there is one.
    async fn read_value<Value: DeserializeOwned>(
        &self,
        hash: String,
        file: &'static str,
    ) -> Result<Option<Value>, TurboError> {
        ArtifactFile::new(self, hash, file)
            .load_text()
            .await?
            .map(|text| Ok(serde_json::from_str(&text)?))
            .transpose()
    }
}
