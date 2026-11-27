//! What a shard's tasks wait for: the setups their tags and missed prerequisites ask.

use std::collections::{BTreeMap, BTreeSet};

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turboshard_plan::{
    CapName, MatrixEntry, PackageName, Tag, TaskKey, TaskName,
};

use crate::turbo::order::TaskNeeds;

/// The capabilities each task asks, per task of the run.
type PerTask = BTreeMap<QueryTaskId, BTreeSet<CapName>>;

/// Reads a built run's tags against the entry's tasks.
pub(crate) struct Needing<'a> {
    /// The run.
    run: &'a Run,
    /// The tasks the entry lists: the ones that miss the cache.
    listed: BTreeSet<TaskKey>,
}

impl<'a> Needing<'a> {
    /// A reader of `run` for the tasks `entry` lists.
    pub(crate) fn new(run: &'a Run, entry: &MatrixEntry) -> Self {
        Self {
            run,
            listed: entry.tasks.keys().cloned().collect(),
        }
    }

    /// Each task's `needs:` tags and its listed prerequisites', transitively.
    pub(crate) fn derive(&self) -> TaskNeeds {
        let own = self.own();
        let mut needs = own.clone();
        while self.spread(&own, &mut needs) {}
        TaskNeeds(
            needs
                .into_iter()
                .map(|(id, caps)| (Self::key(&id), caps))
                .collect(),
        )
    }

    /// The planner's id for turbo's.
    fn key(id: &QueryTaskId) -> TaskKey {
        TaskKey {
            package: PackageName::from(id.package.as_str()),
            task: TaskName::from(id.task.as_str()),
        }
    }

    /// What each task's own tags and its package's ask.
    fn own(&self) -> PerTask {
        self.run
            .task_ids()
            .into_iter()
            .map(|id| {
                let caps = self.caps(&id);
                (id, caps)
            })
            .collect()
    }

    /// The `needs:` tags of one task and its package.
    fn caps(&self, id: &QueryTaskId) -> BTreeSet<CapName> {
        let package = TurboPackage::from(id.package.as_str());
        let own = self
            .run
            .task_definition(id)
            .map(|definition| definition.tags.clone())
            .unwrap_or_default();
        let tags = own.into_iter().chain(self.run.package_tags(&package));
        tags.filter_map(|tag| match Tag::from(tag) {
            Tag::Needs(cap) => Some(cap),
            _ => None,
        })
        .collect()
    }

    /// Adds each listed prerequisite's needs to its dependents; whether any grew.
    fn spread(&self, own: &PerTask, needs: &mut PerTask) -> bool {
        let mut grew = false;
        for id in own.keys() {
            let deps = self.run.task_dependencies(id);
            let listed = deps
                .iter()
                .filter(|dep| self.listed.contains(&Self::key(dep)));
            let inherited: Vec<CapName> = listed
                .flat_map(|dep| needs.get(dep).cloned().unwrap_or_default())
                .collect();
            let held = needs.entry(id.clone()).or_default();
            for cap in inherited {
                grew |= held.insert(cap);
            }
        }
        grew
    }
}
