//! Runs a shard twice in two clones, where the second run is forced or not.

use std::sync::Arc;

use futures::future::join_all;
use turboshard_plan::{CacheForce, MatrixEntry, TaskKey};

use super::matrix_entries::build_hashed_entry;
use super::no_setups::NoSetups;
use super::run_quietly;
use crate::lib_tests::helpers::FixtureWorkspace;
use crate::lib_tests::helpers::WrittenWorkspace;
use crate::lib_tests::helpers::git_clone::GitClone;
use crate::lib_tests::helpers::test_failure::TestFailure;
use crate::shard::ShardOptions;

/// Two clones of one workspace, each of which runs the same shard.
struct ClonePair {
    /// The clone that runs first and fills the cache.
    first: GitClone,
    /// The clone that runs second, which either replays from the cache or is
    /// forced.
    second: GitClone,
}

impl ClonePair {
    /// Clones the workspace twice.
    fn clone_twice(written: &WrittenWorkspace) -> Result<Self, TestFailure> {
        Ok(Self {
            first: GitClone::clone_repository(&written.root_dir())?,
            second: GitClone::clone_repository(&written.root_dir())?,
        })
    }

    /// Runs the entry in the first clone, then in the second one under `force`.
    async fn run_both(
        &self,
        written: &WrittenWorkspace,
        entry: &MatrixEntry,
        force: CacheForce,
    ) -> Result<(), TestFailure> {
        let forcing = ShardOptions {
            force,
            ..written.shard_options()
        };
        let runs = [
            (&self.first, written.shard_options()),
            (&self.second, forcing),
        ];
        for (clone, options) in runs {
            let root = clone.turbo_root()?;
            run_quietly(root, entry, Arc::new(NoSetups), options).await?;
        }
        Ok(())
    }

    /// Reads what a clone's run of the task left in its package's `out` file.
    async fn read_output(clone: &GitClone, task: &TaskKey) -> Option<String> {
        let name = task.package.to_string();
        let package = name.rsplit('-').next().unwrap_or_default();
        let file = format!("packages/{package}/out/{}.txt", task.task);
        tokio::fs::read_to_string(clone.root_path().join(file))
            .await
            .ok()
    }

    /// Reports whether the second run left the first run's output, as a replay
    /// does.
    async fn is_replayed(&self, task: &TaskKey) -> bool {
        let first = Self::read_output(&self.first, task).await;
        first == Self::read_output(&self.second, task).await
    }
}

impl FixtureWorkspace {
    /// Runs the tasks in a clone twice, where the second run replays from the
    /// cache unless it is forced.
    pub(crate) async fn replays_unless_forced(
        &self,
        forced: bool,
    ) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let loaded = written.load_shared_graph().await?;
        let tasks: Vec<_> =
            fixture.list_tasks(written.case).into_iter().collect();
        let entry = build_hashed_entry(&loaded.graph, &tasks, 1);
        let pair = ClonePair::clone_twice(&written)?;
        pair.run_both(&written, &entry, CacheForce::from(forced))
            .await?;
        let replays = join_all(tasks.iter().map(|task| pair.is_replayed(task)));
        let replayed = replays.await.into_iter().all(|replayed| replayed);
        assert_eq!(replayed, !forced || tasks.is_empty());
        Ok(())
    }
}
