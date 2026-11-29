//! The plan and the failed lists a cache stores.

use serde::{Serialize, de::DeserializeOwned};
use turboshard_plan::ShardName;

use super::artifact::ArtifactFile;
use super::{CacheError, FailedList, RemoteCache, RunKey};

/// The value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

/// The value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.ndjson";

impl RemoteCache {
    /// The plan or failed-list file stored under `hash`.
    fn artifact_file(
        &self,
        hash: String,
        file: &'static str,
    ) -> ArtifactFile<'_> {
        ArtifactFile {
            cache: self,
            hash,
            file,
        }
    }

    /// Stores this attempt's plan, for run, defer-to and later weights.
    pub async fn put_plan<Plan: Serialize + Sync>(
        &self,
        at: &RunKey,
        plan: &Plan,
    ) -> Result<(), CacheError> {
        let text = serde_json::to_string(plan)
            .map_err(|error| CacheError::from_value(&error))?;
        self.artifact_file(at.plan_hash(), PLAN_FILE)
            .store_text(&text)
            .await
    }

    /// The plan a run attempt stored, if any.
    pub async fn read_plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, CacheError> {
        let artifact = self.artifact_file(at.plan_hash(), PLAN_FILE);
        artifact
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
        let hash = at.failed_hash(shard);
        let artifact = self.artifact_file(hash, FAILED_FILE);
        artifact.store_text(&failed.to_ndjson()?).await
    }

    /// One shard's failed tasks, if it stored any.
    pub async fn read_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
    ) -> Result<Option<FailedList>, CacheError> {
        let artifact = self.artifact_file(at.failed_hash(shard), FAILED_FILE);
        artifact
            .load_text()
            .await?
            .map(|text| FailedList::from_ndjson(&text))
            .transpose()
    }
}
