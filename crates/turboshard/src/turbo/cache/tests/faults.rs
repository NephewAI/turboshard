//! Stores and reads that fail: the cache warns or reports, never panics.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use crate::environment::{Repository, RunAttempt, RunId};
use crate::turbo::cache::{FailedList, RemoteCache, RunKey, Staging, Stored};
use crate::turbo::graph::Walk;
use crate::turbo::tests::support::{Failure, FixtureWorkspace, Written};

/// Where a cache cannot stage a value.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(super) enum Unstageable {
    /// The cache a graph load built, which has no staging directory.
    NoDirectory,
    /// A staging directory that is a regular file.
    FileInPlace,
}

/// A run key, shard and workspace to store under.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Faults {
    /// Where the staging fails.
    unstageable: Unstageable,
    /// The workspace behind the graph load.
    workspace: FixtureWorkspace,
    /// The shard.
    shard: ShardName,
}

impl Faults {
    /// A key no other case shares.
    fn key(case: usize) -> RunKey {
        RunKey {
            repository: Repository::from(format!("o/fault-{case}")),
            run: RunId(1),
            attempt: RunAttempt(1),
        }
    }

    /// The cache that cannot stage.
    async fn cache(&self, written: &Written) -> Result<RemoteCache, Failure> {
        match self.unstageable {
            Unstageable::NoDirectory => {
                let root = written.root();
                let loaded = written.load(&root, Walk::Shared).await?;
                Ok(loaded.cache)
            }
            Unstageable::FileInPlace => {
                let dir = tempfile::tempdir()?;
                let path = dir.path().to_path_buf();
                let cache = RemoteCache::connect(
                    &written.settings(),
                    Staging(path.clone()),
                )?;
                drop(dir);
                tokio::fs::write(&path, "").await?;
                Ok(cache)
            }
        }
    }

    /// Every store warns and nothing is stored.
    pub(super) async fn check(&self) -> Result<(), Failure> {
        let written = self.workspace.write()?;
        let cache = self.cache(&written).await?;
        let key = Self::key(written.case);
        assert_eq!(cache.put_plan(&key, &1u8).await, Stored::Warned);
        let failed = FailedList::default();
        let put = cache.put_failed(&key, &self.shard, &failed).await;
        assert_eq!(put, Stored::Warned);
        assert!(format!("{cache:?}").starts_with("RemoteCache"));
        Ok(())
    }
}
