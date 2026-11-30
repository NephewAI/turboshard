//! What a shard's tasks wait for: setups their tags and prerequisites ask.

use std::collections::{BTreeMap, BTreeSet};

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turboshard_plan::{
    CapName, MatrixEntry, PackageName, TagRules, TaskKey, TaskName,
};

use crate::order::TaskNeeds;

mod tags;

use self::tags::read_tag_needs;

/// The capabilities each task asks, per task of the run.
type CapabilitiesByTask = BTreeMap<QueryTaskId, BTreeSet<CapName>>;

/// Reads a built run's tags against the entry's tasks.
pub(crate) struct NeedDerivation<'a> {
    /// The run.
    run: &'a Run,
    /// The config's tag rules.
    rules: &'a TagRules,
    /// The tasks the entry lists: the ones that miss the cache.
    listed: BTreeSet<TaskKey>,
}

impl<'a> NeedDerivation<'a> {
    /// A reader of `run` for the tasks `entry` lists, with the config's rules.
    pub(crate) fn new(
        run: &'a Run,
        entry: &MatrixEntry,
        rules: &'a TagRules,
    ) -> Self {
        Self {
            run,
            rules,
            listed: entry.tasks.iter().map(|task| task.id.clone()).collect(),
        }
    }

    /// Each task's `needs:` tags and its listed prerequisites', transitively.
    pub(crate) fn derive_needs(&self) -> TaskNeeds {
        let own = self.collect_own();
        let mut needs = own.clone();
        while self.spread_needs(&own, &mut needs) {}
        TaskNeeds(
            needs
                .into_iter()
                .map(|(id, caps)| (Self::to_task_key(&id), caps))
                .collect(),
        )
    }

    /// The planner's id for turbo's.
    fn to_task_key(id: &QueryTaskId) -> TaskKey {
        TaskKey {
            package: PackageName::from(id.package.as_str()),
            task: TaskName::from(id.task.as_str()),
        }
    }

    /// What each task's own tags and its package's ask.
    fn collect_own(&self) -> CapabilitiesByTask {
        self.run
            .task_ids()
            .into_iter()
            .map(|id| {
                let caps = self.collect_caps(&id);
                (id, caps)
            })
            .collect()
    }

    /// The `needs:` tags of one task: turbo's, its package's and the rules'.
    fn collect_caps(&self, id: &QueryTaskId) -> BTreeSet<CapName> {
        let package = TurboPackage::from(id.package.as_str());
        let own = self
            .run
            .task_definition(id)
            .map(|definition| definition.tags.clone())
            .unwrap_or_default();
        read_tag_needs(
            self.rules,
            &Self::to_task_key(id),
            own,
            self.run.package_tags(&package),
        )
    }

    /// Adds listed prerequisites' needs to dependents; whether any grew.
    fn spread_needs(
        &self,
        own: &CapabilitiesByTask,
        needs: &mut CapabilitiesByTask,
    ) -> bool {
        own.keys().fold(false, |grew, id| {
            let deps = self.run.task_dependencies(id);
            let listed = deps
                .iter()
                .filter(|dep| self.listed.contains(&Self::to_task_key(dep)));
            let inherited: Vec<CapName> = listed
                .flat_map(|dep| needs.get(dep).cloned().unwrap_or_default())
                .collect();
            let held = needs.entry(id.clone()).or_default();
            inherited
                .into_iter()
                .fold(grew, |grew, cap| held.insert(cap) || grew)
        })
    }
}
