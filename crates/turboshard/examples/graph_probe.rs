//! Prints `id hash` for every task of a run, as the in-process graph reads it.
//!
//! Usage: `graph_probe <root> <shared|stock> [--affected=<ref>] <task>...`

use std::{io::Write, process::ExitCode};

use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{
    ConfigEnvironment, ConfigFiles, GitRef, LoadOptions, PackageManagerCheck,
    Probe, RequestedTask, Walk,
};

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();
    let affected = args
        .iter()
        .position(|arg| arg.starts_with("--affected="))
        .map(|index| args.remove(index))
        .and_then(|arg| arg.strip_prefix("--affected=").map(str::to_owned));
    let mut args = args.into_iter();
    let (Some(root), Some(walk)) = (args.next(), args.next()) else {
        return Ok(ExitCode::from(2));
    };
    let root = AbsoluteSystemPathBuf::try_from(std::path::Path::new(&root))?;
    let options = LoadOptions {
        tasks: args.map(RequestedTask::from).collect(),
        walk: if walk == "shared" {
            Walk::Shared
        } else {
            Walk::Stock
        },
        affected_base: affected.map(GitRef::from),
        environment: ConfigEnvironment::default(),
        files: ConfigFiles {
            global_config: root.join_component(".no-global-config"),
            global_auth: root.join_component(".no-global-auth"),
        },
        package_manager: PackageManagerCheck::Required,
    };
    let started = std::time::Instant::now();
    let probe = Probe::load(root, options).await?;
    let mut out = std::io::stdout().lock();
    for task in &probe.tasks {
        let hash = task.hash.as_ref().map_or("null", |hash| hash.as_str());
        writeln!(out, "{} {hash}", task.id)?;
    }
    writeln!(
        std::io::stderr(),
        "{} tasks in {:?}",
        probe.tasks.len(),
        started.elapsed()
    )?;
    Ok(ExitCode::SUCCESS)
}
