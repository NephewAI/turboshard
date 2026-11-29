//! Stores and reads that fail: the cache warns or reports, never panics.

use bolero_generator::TypeGenerator;
use turboshard_plan::ShardName;

use crate::cache::{FailedList, RemoteCache, RunKey};
use crate::graph::GraphWalk;
use crate::tests::support::{FixtureWorkspace, TestFailure, WrittenWorkspace};
use turboshard_plan::{RunAttempt, RunId};

/// Where a cache cannot stage a value.
#[derive(Debug, Clone, Copy)]
pub(super) enum UnstageableStore {
    /// The cache a graph load built, which has no staging directory.
    NoDirectory,
    /// A staging directory that is a regular file.
    FileInPlace,
    /// A staging path that is not absolute.
    Relative,
}

/// A run key, shard and workspace to store under.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct FaultyCache {
    /// The workspace behind the graph load.
    workspace: FixtureWorkspace,
    /// The shard.
    shard: ShardName,
}

impl FaultyCache {
    /// A key no other case shares.
    fn key_for_case(case: usize) -> RunKey {
        RunKey {
            repository: format!("o/fault-{case}"),
            run: RunId(1),
            attempt: RunAttempt(1),
        }
    }

    /// The cache that cannot stage.
    async fn build_faulty_cache(
        &self,
        written: &WrittenWorkspace,
        unstageable: UnstageableStore,
    ) -> Result<RemoteCache, TestFailure> {
        match unstageable {
            UnstageableStore::NoDirectory => {
                let root = written.root_dir();
                let loaded =
                    written.load_graph(&root, GraphWalk::Shared).await?;
                Ok(loaded.cache)
            }
            UnstageableStore::FileInPlace => {
                let dir = tempfile::tempdir()?;
                let path = dir.path().to_path_buf();
                let cache = RemoteCache::connect_remote_cache(
                    &written.turbo_settings(),
                    path.clone(),
                )?;
                drop(dir);
                tokio::fs::write(&path, "").await?;
                Ok(cache)
            }
            UnstageableStore::Relative => {
                let root = written.root_dir();
                let loaded =
                    written.load_graph(&root, GraphWalk::Shared).await?;
                Ok(loaded.cache.with_staging("relative".into()))
            }
        }
    }

    /// Every store warns and nothing is stored, for each way to fail.
    pub(super) async fn check_faulty_cache(&self) -> Result<(), TestFailure> {
        let written = self.workspace.write_workspace()?;
        let key = Self::key_for_case(written.case);
        for unstageable in [
            UnstageableStore::NoDirectory,
            UnstageableStore::FileInPlace,
            UnstageableStore::Relative,
        ] {
            let cache = self.build_faulty_cache(&written, unstageable).await?;
            assert!(cache.put_plan(&key, &1u8).await.is_err());
            let failed = FailedList::default();
            let put = cache.put_failed(&key, &self.shard, &failed).await;
            assert!(put.is_err());
            assert!(format!("{cache:?}").starts_with("RemoteCache"));
        }
        Ok(())
    }
}
