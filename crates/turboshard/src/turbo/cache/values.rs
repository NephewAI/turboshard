//! The plan and the failed lists a cache stores.

use serde::{Serialize, de::DeserializeOwned};
use turboshard_plan::ShardName;

use super::artifact::Artifact;
use super::{ArtifactHash, CacheError, FailedList, RemoteCache, RunKey};

/// The value file inside each plan artifact.
const PLAN_FILE: &str = "plan.json";

/// The value file inside a failed list's artifact.
const FAILED_FILE: &str = "failed.ndjson";

impl RemoteCache {
    /// The plan or failed-list file stored under `hash`.
    fn artifact(&self, hash: ArtifactHash, file: &'static str) -> Artifact<'_> {
        Artifact {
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
            .map_err(|error| CacheError::value(&error))?;
        self.artifact(at.plan_hash(), PLAN_FILE).store(&text).await
    }

    /// The plan a run attempt stored, if any.
    pub async fn plan<Plan: DeserializeOwned>(
        &self,
        at: &RunKey,
    ) -> Result<Option<Plan>, CacheError> {
        let artifact = self.artifact(at.plan_hash(), PLAN_FILE);
        let Some(text) = artifact.load().await? else {
            return Ok(None);
        };
        let plan = serde_json::from_str(&text)
            .map_err(|error| CacheError::value(&error))?;
        Ok(Some(plan))
    }

    /// Stores one shard's failed tasks, for gate and for a deferring run.
    pub async fn put_failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
        failed: &FailedList,
    ) -> Result<(), CacheError> {
        let hash = at.failed_hash(shard);
        let artifact = self.artifact(hash, FAILED_FILE);
        artifact.store(&failed.to_ndjson()?).await
    }

    /// One shard's failed tasks, if it stored any.
    pub async fn failed(
        &self,
        at: &RunKey,
        shard: &ShardName,
    ) -> Result<Option<FailedList>, CacheError> {
        let artifact = self.artifact(at.failed_hash(shard), FAILED_FILE);
        let Some(text) = artifact.load().await? else {
            return Ok(None);
        };
        FailedList::from_ndjson(&text).map(Some)
    }
}
