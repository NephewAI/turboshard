//! Plans stored in the case's cache team for runs of its repository.

use serde::Serialize;

use super::Case;
use super::Failure;
use crate::environment::{Repository, RunAttempt, RunId, VarName, VarValue};
use crate::turbo::cache::{RunKey, Staging};
use crate::turbo::{RemoteCache, TurboSettings};

impl Case {
    /// Stores `value` as the plan of run `id`, first attempt.
    pub(in crate::commands::plan::tests) fn store_plan<
        Value: Serialize + Sync,
    >(
        &self,
        id: u64,
        value: &Value,
    ) -> Result<(), Failure> {
        let key = RunKey {
            repository: Repository::from(format!("{}/repo", self.owner())),
            run: RunId(id),
            attempt: RunAttempt(1),
        };
        let pairs = self
            .settings()
            .into_iter()
            .map(|(name, text)| (VarName::from(name), VarValue::from(text)));
        let settings = TurboSettings::from_pairs(pairs);
        let staging = Staging(self.dir.path().join("stored"));
        std::fs::create_dir_all(&staging.0)?;
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(async {
            let cache = RemoteCache::connect(&settings, staging)?;
            cache.put_plan(&key, value).await;
            cache.finish().await
        })?;
        Ok(())
    }
}
