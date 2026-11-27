//! Prints `id hash` per task: `graph_probe <root> <shared|stock> <task>...`.

use std::{io::Write, process::ExitCode};

use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{PackageManagerCheck, RequestedTask};
use turboshard::turbo::{Graph, LoadOptions, TurboSettings, Walk};
use turboshard_plan::Scope;

#[tokio::main]
async fn main() -> eyre::Result<ExitCode> {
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
    let affected_shown = affected.is_some();
    let walk: WalkArg = walk.parse()?;
    let root = AbsoluteSystemPathBuf::try_from(std::path::Path::new(&root))?;
    let options = LoadOptions {
        tasks: args.map(RequestedTask::from).collect(),
        walk: walk.0,
        affected_base: affected.map(Into::into),
        settings: TurboSettings::default(),
        package_manager: PackageManagerCheck::Required,
    };
    let started = std::time::Instant::now();
    let loaded = Graph::load(root, options).await?;
    let mut out = std::io::stdout().lock();
    for (key, task) in &loaded.graph.tasks {
        let hash = task
            .hash
            .as_ref()
            .map_or("null".to_owned(), ToString::to_string);
        let scope = match task.scope {
            Scope::Affected => "affected",
            Scope::Unaffected => "unaffected",
        };
        if affected_shown {
            writeln!(out, "{key} {hash} {scope}")?;
        } else {
            writeln!(out, "{key} {hash}")?;
        }
    }
    writeln!(
        std::io::stderr(),
        "{} tasks in {:?}",
        loaded.graph.tasks.len(),
        started.elapsed()
    )?;
    Ok(ExitCode::SUCCESS)
}

/// The walk the second argument names.
struct WalkArg(Walk);

/// An argument that is neither `shared` nor `stock`.
#[derive(Debug, thiserror::Error)]
#[error("the walk is `shared` or `stock`")]
struct BadWalk;

impl std::str::FromStr for WalkArg {
    type Err = BadWalk;

    fn from_str(name: &str) -> Result<Self, BadWalk> {
        match name {
            "shared" => Ok(Self(Walk::Shared)),
            "stock" => Ok(Self(Walk::Stock)),
            _ => Err(BadWalk),
        }
    }
}
