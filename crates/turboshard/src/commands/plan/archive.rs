//! Where plan.json goes: the workspace and the remote cache.

use std::path::PathBuf;

use serde::Serialize;

use super::error::PlanFailure;
use crate::environment::RunContext as Workflow;
use crate::turbo::RemoteCache;
use crate::turbo::cache::RunKey;

/// Where plan.json is written in the workspace, for the e2e workflow to upload.
const LOCAL: &str = ".turboshard/plan.json";

/// A plan's two homes.
pub(super) struct Archive {
    /// The checkout.
    pub(super) workspace: PathBuf,
    /// The cache, staged for stores.
    pub(super) cache: RemoteCache,
    /// This attempt's key, when the run is known.
    pub(super) key: Option<RunKey>,
}

impl Archive {
    /// The attempt's key, when the repository, id and attempt are known.
    pub(super) fn key_of(run: &Workflow) -> Option<RunKey> {
        Some(RunKey {
            repository: run.repository.clone()?,
            run: run.run_id?,
            attempt: run.run_attempt?,
        })
    }

    /// Writes it locally and to the cache; a failed store or finish warns.
    pub(super) async fn store<Plan: Serialize + Sync>(
        &self,
        file: &Plan,
    ) -> Result<(), PlanFailure> {
        let json = serde_json::to_string(file)?;
        self.write_local(&json);
        self.upload(file).await;
        if let Err(error) = self.cache.finish().await {
            tracing::warn!(%error, "couldn't finish the remote cache uploads");
        }
        Ok(())
    }

    /// Hands the file to the cache, which warns when it can't store it.
    async fn upload<Plan: Serialize + Sync>(&self, file: &Plan) {
        let Some(key) = &self.key else {
            tracing::warn!("the run is unknown, so plan.json isn't stored");
            return;
        };
        let stored = self.cache.put_plan(key, file).await;
        stored
            .inspect_err(
                |error| tracing::warn!(%error, "couldn't store plan.json"),
            )
            .ok();
    }

    /// Writes the file under the workspace; a failure warns.
    fn write_local(&self, json: &str) {
        let path = self.workspace.join(LOCAL);
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&path, json));
        if let Err(error) = written {
            tracing::warn!(%error, "couldn't write {LOCAL}");
        }
    }
}
