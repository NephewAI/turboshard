//! Test code that builds a one-shard matrix entry.

use std::collections::BTreeMap;
use std::time::Duration;

use turboshard_plan::{
    CapFlag, CapName, CpuCount, JobGroup, MatrixEntry, MatrixTask, PoolName,
    Rendered, RenderedRunsOn, RunnerRam, ShardIndex, ShardName,
    TaskConcurrency, TaskWorkers,
};

/// Builds the matrix entry that lists `tasks` and the setups it needs.
pub(crate) fn build_matrix_entry(
    tasks: Vec<MatrixTask>,
    needs: BTreeMap<CapName, CapFlag>,
) -> MatrixEntry {
    MatrixEntry {
        name: ShardName::from("linux 1/1 · test"),
        group: JobGroup::from("default"),
        index: ShardIndex(1),
        pool: PoolName::from("linux"),
        runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
        cpus: CpuCount::default(),
        ram: RunnerRam(8),
        concurrency: TaskConcurrency::default(),
        workers: TaskWorkers(1),
        seconds: Duration::from_secs(1),
        needs,
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        tasks,
    }
}
