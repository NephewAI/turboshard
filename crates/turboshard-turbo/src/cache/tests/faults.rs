//! Stores and reads that fail: the cache warns or reports, never panics.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use crate::cache::{FailedList, RemoteCache, RunKey};
use crate::graph::GraphWalk;
use crate::tests::support::{Failure, FixtureWorkspace, Written};
use turboshard_plan::{RunAttempt, RunId};

/// Where a cache cannot stage a value.
#[derive(Debug, Clone, Copy)]
pub(super) enum Unstageable {
    /// The cache a graph load built, which has no staging directory.
    NoDirectory,
    /// A staging directory that is a regular file.
    FileInPlace,
    /// A staging path that is not absolute.
    Relative,
}

/// A run key, shard and workspace to store under.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Faults {
    /// The workspace behind the graph load.
    workspace: FixtureWorkspace,
    /// The shard.
    shard: ShardName,
}

impl Faults {
    /// A key no other case shares.
    fn key(case: usize) -> RunKey {
        RunKey {
            repository: format!("o/fault-{case}"),
            run: RunId(1),
            attempt: RunAttempt(1),
        }
    }

    /// The cache that cannot stage.
    async fn cache(
        &self,
        written: &Written,
        unstageable: Unstageable,
    ) -> Result<RemoteCache, Failure> {
        match unstageable {
            Unstageable::NoDirectory => {
                let root = written.root();
                let loaded = written.load(&root, GraphWalk::Shared).await?;
                Ok(loaded.cache)
            }
            Unstageable::FileInPlace => {
                let dir = tempfile::tempdir()?;
                let path = dir.path().to_path_buf();
                let cache =
                    RemoteCache::connect(&written.settings(), path.clone())?;
                drop(dir);
                tokio::fs::write(&path, "").await?;
                Ok(cache)
            }
            Unstageable::Relative => {
                let root = written.root();
                let loaded = written.load(&root, GraphWalk::Shared).await?;
                Ok(loaded.cache.staged_in("relative".into()))
            }
        }
    }

    /// Every store warns and nothing is stored, for each way to fail.
    pub(super) async fn check(&self) -> Result<(), Failure> {
        let written = self.workspace.write()?;
        let key = Self::key(written.case);
        for unstageable in [
            Unstageable::NoDirectory,
            Unstageable::FileInPlace,
            Unstageable::Relative,
        ] {
            let cache = self.cache(&written, unstageable).await?;
            assert!(cache.put_plan(&key, &1u8).await.is_err());
            let failed = FailedList::default();
            let put = cache.put_failed(&key, &self.shard, &failed).await;
            assert!(put.is_err());
            assert!(format!("{cache:?}").starts_with("RemoteCache"));
        }
        Ok(())
    }
}
