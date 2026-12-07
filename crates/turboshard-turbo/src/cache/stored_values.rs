//! The plan and the failed lists a cache stores.

use serde::{Serialize, de::DeserializeOwned};
use turboshard_plan::ShardName;

use super::artifact_file::ArtifactFile;
use super::{FailedRecord, RemoteCache, RunKey};
use crate::TurboError;

/// The value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

/// The value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.json";

impl RemoteCache {
    /// Stores this attempt's plan, for run, defer-to and later weights.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Result<(), TurboError> {
        self.put_value(at.derive_plan_hash(), PLAN_FILE, plan).await
    }

    /// The plan a run attempt stored, if any.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, TurboError> {
        self.read_value(at.derive_plan_hash(), PLAN_FILE).await
    }

    /// Stores one shard's failed tasks, for gate and for a deferring run.
    pub async fn put_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
        failed: &[FailedRecord],
    ) -> Result<(), TurboError> {
        self.put_value(at.derive_failed_hash(shard), FAILED_FILE, failed)
            .await
    }

    /// One shard's failed tasks, if it stored any.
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

    /// The JSON value in the `file` of the artifact under `hash`, if any.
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
