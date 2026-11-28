//! Which capabilities each gate of a shard asks for.

use std::collections::BTreeSet;
use std::sync::Arc;

use turboshard_plan::{CapFlag, CapName, ScriptPresence, TaskKey, TaskTag};

use crate::turbo::graph::{Graph, Walk};
use crate::turbo::shard::Shard;
use crate::turbo::tests::support::{
    Entries, Failure, FixtureWorkspace, Git, Recording,
};

/// The capabilities every case's tags can ask for.
const CAPS: [&str; 2] = ["first", "second"];

/// The needs one case's shard asked for.
pub(super) struct Asked;

impl Asked {
    /// The `needs:` tags of a task and its package.
    fn own(graph: &Graph, key: &TaskKey) -> BTreeSet<CapName> {
        let task = graph.tasks.get(key);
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
    fn scripted(graph: &Graph, key: &TaskKey) -> bool {
        let task = graph.tasks.get(key);
        task.is_some_and(|task| task.script == ScriptPresence::Present)
    }

    /// A task's own needs and its listed prerequisites', transitively.
    fn needs(
        graph: &Graph,
        listed: &BTreeSet<TaskKey>,
        key: &TaskKey,
    ) -> BTreeSet<CapName> {
        let mut seen = BTreeSet::from([key.clone()]);
        let mut todo = vec![key.clone()];
        let mut caps = BTreeSet::new();
        while let Some(next) = todo.pop() {
            caps.extend(Self::own(graph, &next));
            let keys: Vec<&TaskKey> = graph.tasks.keys().collect();
            let task = graph.tasks.get(&next);
            let deps = task
                .map(|task| task.deps.iter().filter_map(|dep| keys.get(dep.0)));
            for dep in deps.into_iter().flatten().map(|key| (*key).clone()) {
                if listed.contains(&dep) && seen.insert(dep.clone()) {
                    todo.push(dep);
                }
            }
        }
        caps
    }

    /// Runs every task as one shard; the gates ask what the tags say.
    pub(super) async fn check(
        fixture: &FixtureWorkspace,
    ) -> Result<(), Failure> {
        let fixture = fixture.passing();
        let written = fixture.write()?;
        let listed = fixture.tasks(written.case);
        let loaded = written.load(&written.root(), Walk::Shared).await?;
        let tasks: Vec<_> = listed.iter().cloned().collect();
        let mut entry = Entries::entry(&loaded.graph, &tasks, 1);
        entry.needs = CAPS
            .iter()
            .map(|cap| (CapName::from(*cap), CapFlag::On))
            .collect();
        let expected: BTreeSet<_> = listed
            .iter()
            .filter(|key| Self::scripted(&loaded.graph, key))
            .map(|key| Self::needs(&loaded.graph, &listed, key))
            .filter(|caps| !caps.is_empty())
            .collect();
        let recording = Arc::new(Recording::default());
        let clone = Git::clone_of(&written.root())?;
        let root = Git::clone_root(&clone)?;
        let options = written.shard_options();
        let ran = Shard::run(root, &entry, recording.clone(), options);
        Box::pin(ran).await?;
        assert_eq!(recording.asked(), expected);
        Ok(())
    }
}
