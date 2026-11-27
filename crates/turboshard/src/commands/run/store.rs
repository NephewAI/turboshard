//! Where failed tasks go: the remote cache on GitHub, a file elsewhere.

use std::path::PathBuf;

use turboshard_plan::MatrixEntry;

use super::RunError;
use super::github::Connection;
use super::workspace::Workspace;
use crate::actions::protocol::Message;
use crate::environment::Environment;
use crate::turbo::cache::{FailedList, RemoteCache, Staging};
use crate::turbo::settings::TurboSettings;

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
        self.workspace
            .root
            .join(".turboshard")
            .join("failed.ndjson")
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
        let staging = Staging(self.workspace.temp.clone());
        let cache = RemoteCache::connect(&settings, staging)?;
        cache.put_failed(&key, &self.entry.name, list).await;
        Ok(cache.finish().await?)
    }

    /// Writes one JSON line per failed task, under `.turboshard`.
    async fn write(&self, list: &FailedList) -> Result<(), RunError> {
        let path = self.file();
        let lines: Result<Vec<String>, _> =
            list.0.iter().map(serde_json::to_string).collect();
        let lines = lines.map_err(|error| RunError::Write {
            what: Message::from(path.display().to_string()),
            source: std::io::Error::other(error),
        })?;
        let text = lines.iter().fold(String::new(), |mut all, line| {
            all.push_str(line);
            all.push('\n');
            all
        });
        let wrong = |source| RunError::Write {
            what: Message::from(path.display().to_string()),
            source,
        };
        if let Some(directory) = path.parent() {
            tokio::fs::create_dir_all(directory).await.map_err(wrong)?;
        }
        tokio::fs::write(&path, text).await.map_err(wrong)
    }
}
