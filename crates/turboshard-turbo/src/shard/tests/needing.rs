//! Which capabilities each gate of a shard asks for.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::{CapFlag, CapName, ScriptPresence, TaskKey, TaskTag};

use crate::graph::{GraphWalk, TaskGraph};

use crate::tests::support::{
    FixtureWorkspace, GitClone, RecordingSetups, TestFailure,
    build_hashed_entry, run_quietly,
};

/// The capabilities every case's tags can ask for.
const CAPS: [&str; 2] = ["first", "second"];

/// The `needs:` tags of a task and its package.
fn find_own_needs(graph: &TaskGraph, key: &TaskKey) -> BTreeSet<CapName> {
    let task = graph.tasks.find_task(key);
    let tags = task
        .into_iter()
        .flat_map(|task| task.tags.iter().chain(task.package_tags.iter()));
    tags.filter_map(|tag| match tag {
        TaskTag::Needs(cap) => Some(cap.clone()),
        _ => None,
    })
    .collect()
}

/// Whether the task has a script, so it runs and passes a gate.
fn is_scripted(graph: &TaskGraph, key: &TaskKey) -> bool {
    let task = graph.tasks.find_task(key);
    task.is_some_and(|task| task.script == ScriptPresence::Present)
}

/// A task's own needs and its listed prerequisites', transitively.
fn expect_needs(
    graph: &TaskGraph,
    listed: &BTreeSet<TaskKey>,
    key: &TaskKey,
) -> BTreeSet<CapName> {
    let mut seen = BTreeSet::from([key.clone()]);
    let mut todo = vec![key.clone()];
    let mut caps = BTreeSet::new();
    while let Some(next) = todo.pop() {
        caps.extend(find_own_needs(graph, &next));
        let task = graph.tasks.find_task(&next);
        let deps = task.map(|task| {
            task.deps.iter().filter_map(|dep| graph.tasks.get(dep.0))
        });
        for dep in deps.into_iter().flatten().map(|(key, _)| key.clone()) {
            if listed.contains(&dep) && seen.insert(dep.clone()) {
                todo.push(dep);
            }
        }
    }
    caps
}

impl FixtureWorkspace {
    /// Runs every task as one shard; the gates ask what the tags say.
    pub(super) async fn check_task_needs(&self) -> Result<(), TestFailure> {
        let fixture = self.with_passing_tasks();
        let written = fixture.write_workspace()?;
        let listed = fixture.list_tasks(written.case);
        let loaded = written
            .load_graph(&written.root_dir(), GraphWalk::Shared)
            .await?;
        let tasks: Vec<_> = listed.iter().cloned().collect();
        let mut entry = build_hashed_entry(&loaded.graph, &tasks, 1);
        entry.needs = CAPS
            .iter()
            .map(|cap| (CapName::from(*cap), CapFlag::On))
            .collect();
        let expected: BTreeSet<_> = listed
            .iter()
            .filter(|key| is_scripted(&loaded.graph, key))
            .map(|key| expect_needs(&loaded.graph, &listed, key))
            .filter(|caps| !caps.is_empty())
            .collect();
        let recording = Arc::new(RecordingSetups::default());
        let clone = GitClone::clone_repository(&written.root_dir())?;
        let root = clone.turbo_root()?;
        let options = written.shard_options();
        run_quietly(root, &entry, recording.clone(), options).await?;
        assert_eq!(recording.collect_asked_needs(), expected);
        Ok(())
    }
}
