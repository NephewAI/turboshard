//! Runs tasks as one shard, for the SIGTERM test: `shard_runner <root> <id>...`

use std::collections::BTreeMap;
use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;

use indexmap::IndexMap;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::Logging;
use turboshard::environment::{Host, LogLevel};
use turboshard::readiness::{Exports, Readiness, Waiting};
use turboshard::turbo::order::BasePath;
use turboshard::turbo::output::TaskOutput;
use turboshard::turbo::shard::{Shard, ShardExit, ShardOptions};
use turboshard_plan::{
    CapName, Concurrency, Cpus, JobGroup, MatrixEntry, MatrixTask, PoolName,
    Ram, Rendered, RenderedRunsOn, Seconds, ShardIndex, ShardName, TaskKey,
    Workers,
};

/// A shard with no setups.
struct NoSetups;

impl Readiness for NoSetups {
    fn wait(&self, _needs: &std::collections::BTreeSet<CapName>) -> Waiting {
        Box::pin(async { Ok(Exports::default()) })
    }
}

#[tokio::main]
async fn main() -> eyre::Result<ExitCode> {
    let mut args = std::env::args().skip(1);
    let root = args
        .next()
        .ok_or_else(|| eyre::eyre!("usage: shard_runner <root> <task>..."))?;
    let tasks: IndexMap<TaskKey, MatrixTask> = args
        .map(|id| {
            let key: TaskKey = id.parse()?;
            let task = MatrixTask {
                seconds: Seconds(1),
                hash: None,
                env: BTreeMap::new(),
            };
            Ok::<_, eyre::Report>((key, task))
        })
        .collect::<Result<_, _>>()?;
    Logging::with(LogLevel::Warn, Host::Local)
        .with_hook(TaskOutput::install)
        .install()?;
    let entry = MatrixEntry {
        name: ShardName::from("linux 1/1 · test"),
        group: JobGroup::from("default"),
        index: ShardIndex(1),
        pool: PoolName::from("test"),
        runs_on: RenderedRunsOn::Label(Rendered::from("ubuntu")),
        cpus: Cpus(2),
        ram: Ram(8),
        concurrency: Concurrency(2),
        workers: Workers(1),
        seconds: Seconds(1),
        needs: BTreeMap::new(),
        has: BTreeMap::new(),
        env: BTreeMap::new(),
        tasks,
    };
    let root = AbsoluteSystemPathBuf::try_from(std::path::Path::new(&root))?;
    let options = ShardOptions {
        path: BasePath::default(),
        ..ShardOptions::default()
    };
    let outcome = Shard::run(root, &entry, Arc::new(NoSetups), options).await?;
    writeln!(std::io::stdout(), "shard exit: {:?}", outcome.exit)?;
    Ok(match outcome.exit {
        ShardExit::Passed => ExitCode::SUCCESS,
        _ => ExitCode::from(1),
    })
}
