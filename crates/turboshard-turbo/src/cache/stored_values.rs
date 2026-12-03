//! The plan and the failed lists a cache stores.

use serde::{Serialize, de::DeserializeOwned};
use turboshard_plan::ShardName;

use super::artifact_file::ArtifactFile;
use super::{CacheError, FailedList, RemoteCache, RunKey};

/// The value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

/// The value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.ndjson";

impl RemoteCache {
    /// Stores this attempt's plan, for run, defer-to and later weights.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Result<(), CacheError> {
        let text = serde_json::to_string(plan)
            .map_err(|error| CacheError::from_value(&error))?;
        ArtifactFile::new(self, at.derive_plan_hash(), PLAN_FILE)
            .store_text(&text)
            .await
    }

    /// The plan a run attempt stored, if any.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, CacheError> {
        ArtifactFile::new(self, at.derive_plan_hash(), PLAN_FILE)
            .load_text()
            .await?
            .map(|text| {
                serde_json::from_str(&text)
                    .map_err(|error| CacheError::from_value(&error))
            })
            .transpose()
    }

    /// Stores one shard's failed tasks, for gate and for a deferring run.
    pub async fn put_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
        failed: &FailedList,
    ) -> Result<(), CacheError> {
        let hash = at.derive_failed_hash(shard);
        ArtifactFile::new(self, hash, FAILED_FILE)
            .store_text(&failed.encode_ndjson()?)
            .await
    }

    /// One shard's failed tasks, if it stored any.
    pub async fn read_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
    ) -> Result<Option<FailedList>, CacheError> {
        ArtifactFile::new(self, at.derive_failed_hash(shard), FAILED_FILE)
            .load_text()
            .await?
            .map(|text| text.parse())
            .transpose()
    }
}
