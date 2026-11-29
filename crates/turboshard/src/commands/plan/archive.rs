//! Where plan.json goes: the workspace and the remote cache.

use std::path::PathBuf;

use serde::Serialize;

use super::error::PlanFailure;
use crate::commands::CheckoutWorkspace;
use crate::commands::MissingRunVariable;
use crate::commands::RunKeys;
use turboshard_setups::RunContext;
use turboshard_turbo::RemoteCache;
use turboshard_turbo::cache::RunKey;

/// Where plan.json is written in the workspace, for the e2e workflow to upload.
const LOCAL: &str = ".turboshard/plan.json";

/// A plan's two homes.
pub(super) struct PlanArchive {
    /// The checkout.
    pub(super) workspace: PathBuf,
    /// The cache, staged for stores.
    pub(super) cache: RemoteCache,
    /// This attempt's key.
    pub(super) key: RunKey,
}

impl PlanArchive {
    /// The archive of this attempt's plan, in `cache` and under `workspace`.
    pub(super) fn new(
        workspace: &CheckoutWorkspace,
        cache: RemoteCache,
        run: &RunContext,
    ) -> Result<Self, MissingRunVariable> {
        Ok(Self {
            workspace: workspace.root.clone(),
            cache,
            key: RunKeys::of_context(run)?,
        })
    }

    /// Writes it locally and to the cache; a failed store or finish warns.
    pub(super) async fn write_plan_locally_and_cache<Plan: Serialize + Sync>(
        &self,
        file: &Plan,
    ) -> Result<(), PlanFailure> {
        let json = serde_json::to_string(file)?;
        self.write_local(&json);
        self.upload_to_cache(file).await;
        if let Err(error) = self.cache.finish_uploads().await {
            tracing::warn!(%error, "couldn't finish the remote cache uploads");
        }
        Ok(())
    }

    /// Hands the file to the cache, which warns when it can't store it.
    async fn upload_to_cache<Plan: Serialize + Sync>(&self, file: &Plan) {
        let stored = self.cache.put_plan(&self.key, file).await;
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
