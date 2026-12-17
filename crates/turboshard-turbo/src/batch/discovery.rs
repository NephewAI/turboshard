//! Finds the tasks of a shard that the config's batch rules make members.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use turborepo_run::Run;
use turboshard_plan::{BatchDefinition, BatchRules, MatrixEntry, TaskKey};

/// A task that runs in a batch.
#[derive(Debug, Clone)]
pub(crate) struct BatchMember {
    /// The batch definition of the task's name.
    pub(crate) definition: Arc<BatchDefinition>,
    /// The task's package directory, relative to the repository root.
    pub(crate) dir: String,
}

/// Reads the script `task` of the package in `dir` under `root`.
fn read_script(root: &Path, dir: &str, task: &str) -> Option<String> {
    let text = std::fs::read_to_string(root.join(dir).join("package.json"));
    let manifest: serde_json::Value = serde_json::from_str(&text.ok()?).ok()?;
    let script = manifest.get("scripts")?.get(task)?;
    script.as_str().map(str::to_owned)
}

/// Lists the tasks of `entry` that `rules` make members: those whose name has
/// a definition and whose package script is the definition's script, when it
/// names one.
pub(crate) fn discover_members(
    run: &Run,
    entry: &MatrixEntry,
    rules: &BatchRules,
    root: &Path,
) -> BTreeMap<TaskKey, BatchMember> {
    let graph = run.pkg_dep_graph();
    let found = entry.tasks.iter().filter_map(|planned| {
        let key = &planned.id;
        let definition = rules.find_definition(&key.task)?;
        let dir =
            graph.package_dir(&key.package.to_string().as_str().into())?;
        let dir = dir.to_string();
        let script = read_script(root, &dir, &key.task.to_string());
        let wanted = definition.script.as_ref();
        wanted
            .is_none_or(|wanted| {
                script.is_some_and(|text| wanted.is_script(&text))
            })
            .then(|| {
                let definition = Arc::new(definition.clone());
                (key.clone(), BatchMember { definition, dir })
            })
    });
    found.collect()
}
