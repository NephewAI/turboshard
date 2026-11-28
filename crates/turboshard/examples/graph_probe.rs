//! Prints `id hash` per task of a probe given as JSON on `stdin`.

use std::{io::Write, path::PathBuf, process::ExitCode};

use serde::Deserialize;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::{
    environment::GitRef,
    turbo::{
        Graph, LoadOptions, TurboSettings, Walk,
        graph::{PackageManagerCheck, RequestedTask},
    },
};
use turboshard_plan::{AffectedScope, TaskKey, TurboTask};

/// The walk `INPUT_WALK` names.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum WalkChoice {
    /// The shared walk over the in-memory snapshot.
    Shared,
    /// Turbo's stock walk over the disk.
    Stock,
}

impl From<WalkChoice> for Walk {
    fn from(choice: WalkChoice) -> Self {
        match choice {
            WalkChoice::Shared => Self::Shared,
            WalkChoice::Stock => Self::Stock,
        }
    }
}

/// The probe: `{"root": "/repo", "walk": "shared", "tasks": ["build"]}`.
#[derive(Debug, Deserialize)]
struct Probe {
    /// The repository.
    root: PathBuf,
    /// `shared` or `stock`.
    walk: WalkChoice,
    /// The tasks to request.
    tasks: Vec<String>,
    /// The base ref, which adds each task's scope.
    affected: Option<GitRef>,
}

impl Probe {
    /// The line printed for one task.
    fn row(&self, key: &TaskKey, task: &TurboTask) -> String {
        let hash = task
            .hash
            .as_ref()
            .map_or("null".to_owned(), ToString::to_string);
        let scope = match task.scope {
            AffectedScope::Affected => "affected",
            AffectedScope::Unaffected => "unaffected",
        };
        match self.affected {
            Some(_) => format!("{key} {hash} {scope}"),
            None => format!("{key} {hash}"),
        }
    }

    /// Loads the graph and prints every task's hash.
    async fn run(self) -> eyre::Result<()> {
        let options = LoadOptions {
            tasks: self
                .tasks
                .iter()
                .cloned()
                .map(RequestedTask::from)
                .collect(),
            walk: self.walk.into(),
            affected_base: self.affected.clone(),
            settings: TurboSettings::default(),
            package_manager: PackageManagerCheck::Required,
        };
        let started = std::time::Instant::now();
        let root = AbsoluteSystemPathBuf::try_from(self.root.as_path())?;
        let loaded = Graph::load(root, options).await?;
        let mut out = std::io::stdout().lock();
        for (key, task) in &loaded.graph.tasks {
            writeln!(out, "{}", self.row(key, task))?;
        }
        let count = loaded.graph.tasks.len();
        writeln!(
            std::io::stderr(),
            "{count} tasks in {:?}",
            started.elapsed()
        )?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> eyre::Result<ExitCode> {
    let probe: Probe = serde_json::from_reader(std::io::stdin().lock())?;
    probe.run().await?;
    Ok(ExitCode::SUCCESS)
}
