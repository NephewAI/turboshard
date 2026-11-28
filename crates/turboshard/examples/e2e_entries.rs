//! Prints matrix entries; stdin holds `<root> <shards> <task>...`.

use std::collections::BTreeMap;
use std::io::Write;
use std::process::ExitCode;

use indexmap::IndexMap;
use tokio::io::{AsyncBufReadExt, BufReader};
use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{PackageManagerCheck, RequestedTask};
use turboshard::turbo::{Graph, LoadOptions, TurboSettings, Walk};
use turboshard_plan::{
    CpuCount, DurationSeconds, JobGroup, MatrixEntry, MatrixTask, PoolName,
    Rendered, RenderedRunsOn, RunnerRam, ScriptPresence, ShardIndex, ShardName,
    TaskConcurrency, TaskKey, TaskWorkers,
};

/// The tasks of one shard.
type Tasks = IndexMap<TaskKey, MatrixTask>;

/// One shard of the entries.
fn entry(tasks: Tasks, index: u16, total: usize) -> MatrixEntry {
    MatrixEntry {
        name: ShardName::from(format!("linux {index}/{total} · e2e")),
        group: JobGroup::from("linux"),
        index: ShardIndex(index),
        pool: PoolName::from("linux"),
        runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
        cpus: CpuCount::default(),
        ram: RunnerRam(8),
        concurrency: TaskConcurrency::default(),
        workers: TaskWorkers(1),
        seconds: DurationSeconds(1),
        needs: BTreeMap::new(),
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        tasks,
    }
}

/// Deals the graph's scripted tasks round-robin into `count` shards.
fn deal(graph: &Graph, count: usize) -> Vec<Tasks> {
    let mut shards: Vec<Tasks> = vec![IndexMap::new(); count.max(1)];
    let scripted = graph
        .tasks
        .iter()
        .filter(|(_, task)| task.script == ScriptPresence::Present);
    for (at, (key, task)) in scripted.enumerate() {
        let hash = task.hash.clone();
        let matrix = MatrixTask {
            seconds: DurationSeconds(1),
            hash,
            env: BTreeMap::new(),
        };
        let slot = at.checked_rem(shards.len()).unwrap_or(0);
        if let Some(shard) = shards.get_mut(slot) {
            shard.insert(key.clone(), matrix);
        }
    }
    shards
}

#[tokio::main]
async fn main() -> eyre::Result<ExitCode> {
    let mut line = String::new();
    BufReader::new(tokio::io::stdin())
        .read_line(&mut line)
        .await?;
    let mut args = line.split_whitespace().map(str::to_owned);
    let (Some(root), Some(count)) = (args.next(), args.next()) else {
        return Ok(ExitCode::from(2));
    };
    let root = AbsoluteSystemPathBuf::try_from(std::path::Path::new(&root))?;
    let options = LoadOptions {
        tasks: args.map(RequestedTask::from).collect(),
        walk: Walk::Shared,
        affected_base: None,
        settings: TurboSettings::default(),
        package_manager: PackageManagerCheck::Required,
    };
    let loaded = Graph::load(root, options).await?;
    let shards = deal(&loaded.graph, count.parse()?);
    let total = shards.len();
    let entries: Vec<MatrixEntry> = shards
        .into_iter()
        .zip(1u16..)
        .map(|(tasks, index)| entry(tasks, index, total))
        .collect();
    writeln!(std::io::stdout(), "{}", serde_json::to_string(&entries)?)?;
    Ok(ExitCode::SUCCESS)
}
