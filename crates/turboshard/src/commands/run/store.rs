//! Where failed tasks go: the remote cache on GitHub, a file elsewhere.

use std::path::PathBuf;

use turboshard_plan::MatrixEntry;

use super::RunError;
use super::github::Connection;
use super::workspace::Workspace;
use crate::actions::protocol::Message;
use crate::environment::Environment;
use crate::turbo::cache::{FailedList, RemoteCache};
use crate::turbo::settings::TurboSettings;

/// Where the shard keeps its files in the checkout.
const DIRECTORY: &str = ".turboshard";

/// Stores a shard's failed list.
#[derive(Debug, Clone, Copy)]
pub struct FailedStore<'a> {
    /// The run's environment.
    pub environment: &'a Environment,
    /// Where the shard ran.
    pub workspace: &'a Workspace,
    /// The shard.
    pub entry: &'a MatrixEntry,
}

impl FailedStore<'_> {
    /// Where the failed list goes outside Actions.
    #[must_use]
    pub fn file(&self) -> PathBuf {
        self.workspace.root.join(DIRECTORY).join("failed.ndjson")
    }

    /// Stores the list; with no failures, a file outside Actions still says so.
    pub async fn save(&self, list: &FailedList) -> Result<(), RunError> {
        if self.environment.run.on_github() {
            self.upload(list).await
        } else {
            self.write(list).await
        }
    }

    /// Stores a non-empty list under this run, attempt and shard.
    async fn upload(&self, list: &FailedList) -> Result<(), RunError> {
        if list.0.is_empty() {
            return Ok(());
        }
        let key = Connection(self.environment).key()?;
        let settings = TurboSettings::from_environment(self.environment);
        let staging = self.workspace.temp.clone();
        let cache = RemoteCache::connect(&settings, staging)?;
        let stored = cache.put_failed(&key, &self.entry.name, list).await;
        stored
            .inspect_err(|error| {
                tracing::warn!(%error, "couldn't store the failed list");
            })
            .ok();
        Ok(cache.finish().await?)
    }

    /// Writes one JSON line per failed task, under `.turboshard`.
    async fn write(&self, list: &FailedList) -> Result<(), RunError> {
        let path = self.file();
        let mut text = String::new();
        for record in &list.0 {
            text.push_str(&serde_json::to_string(record)?);
            text.push('\n');
        }
        let wrong = |source| RunError::Write {
            what: Message::from(path.display().to_string()),
            source,
        };
        let directory = self.workspace.root.join(DIRECTORY);
        tokio::fs::create_dir_all(&directory).await.map_err(wrong)?;
        tokio::fs::write(&path, text).await.map_err(wrong)
    }
}
