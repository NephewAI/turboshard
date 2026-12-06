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

impl TaskGraph {
    /// The `needs:` tags of a task and its package.
    fn find_own_needs(&self, key: &TaskKey) -> BTreeSet<CapName> {
        let task = self.tasks.find_task(key);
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
    fn is_scripted(&self, key: &TaskKey) -> bool {
        let task = self.tasks.find_task(key);
        task.is_some_and(|task| task.script == ScriptPresence::Present)
    }

    /// The task and the prerequisites reachable through those `follow` takes.
    fn find_reachable(
        &self,
        key: &TaskKey,
        follow: impl Fn(&TaskKey) -> bool,
    ) -> BTreeSet<TaskKey> {
        let mut seen = BTreeSet::from([key.clone()]);
        let mut todo = vec![key.clone()];
        while let Some(next) = todo.pop() {
            let task = self.tasks.find_task(&next);
            let deps = task.into_iter().flat_map(|task| &task.deps);
            let deps = deps.filter_map(|dep| self.tasks.get(dep.0));
            for (dep, _) in deps {
                if follow(dep) && seen.insert(dep.clone()) {
                    todo.push(dep.clone());
                }
            }
        }
        seen
    }

    /// What each gate asks: every scripted task and what it waits on, no-ops too.
    fn find_expected_gates(
        &self,
        listed: &BTreeSet<TaskKey>,
    ) -> BTreeSet<BTreeSet<CapName>> {
        let scripted = listed.iter().filter(|key| self.is_scripted(key));
        let visited: BTreeSet<_> = scripted
            .flat_map(|key| self.find_reachable(key, |_| true))
            .collect();
        let asked = visited
            .iter()
            .map(|key| self.find_inherited_needs(listed, key));
        asked.filter(|caps| !caps.is_empty()).collect()
    }

    /// A task's own needs and its listed prerequisites', transitively.
    fn find_inherited_needs(
        &self,
        listed: &BTreeSet<TaskKey>,
        key: &TaskKey,
    ) -> BTreeSet<CapName> {
        let reached = self.find_reachable(key, |dep| listed.contains(dep));
        reached
            .iter()
            .flat_map(|task| self.find_own_needs(task))
            .collect()
    }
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
        let expected = loaded.graph.find_expected_gates(&listed);
        let recording = Arc::new(RecordingSetups::default());
        let clone = GitClone::clone_repository(&written.root_dir())?;
        let root = clone.turbo_root()?;
        let options = written.shard_options();
        run_quietly(root, &entry, recording.clone(), options).await?;
        assert_eq!(recording.collect_asked_needs(), expected);
        Ok(())
    }
}
