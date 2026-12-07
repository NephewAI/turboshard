//! Derives which setup capabilities each task of a shard waits for, from its
//! tags and its prerequisites' tags.

use std::collections::{BTreeMap, BTreeSet};

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::package_graph::PackageName as TurboPackage;
use turborepo_run::Run;
use turboshard_plan::{CapName, MatrixEntry, TagRules, TaskKey};

use crate::graph::to_task_key;
use crate::scheduler::TaskNeeds;

mod tag_needs;

use self::tag_needs::read_tag_needs;

/// The set of capabilities that each task of the run asks for.
type CapabilitiesByTask = BTreeMap<QueryTaskId, BTreeSet<CapName>>;

/// Reads the tags of a built run and derives what the entry's tasks wait for.
pub(crate) struct NeedDerivation<'a> {
    /// The built turbo run whose tags are read.
    run: &'a Run,
    /// The tag rules from the config, which add tags to matching tasks.
    rules: &'a TagRules,
    /// The tasks that the matrix entry lists, which are the ones that miss the
    /// cache.
    listed: BTreeSet<TaskKey>,
}

impl<'a> NeedDerivation<'a> {
    /// Creates a reader of `run` for the tasks that `entry` lists, using the
    /// config's tag rules.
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

    /// Derives each task's `needs:` tags together with those of its listed
    /// prerequisites, transitively.
    pub(crate) fn derive_needs(&self) -> TaskNeeds {
        let own = self.collect_own();
        let inherit = |id: &QueryTaskId| {
            (to_task_key(id), self.collect_inherited(&own, id))
        };
        TaskNeeds(own.keys().map(inherit).collect())
    }

    /// Collects the capabilities that each task's own tags and its package's
    /// tags ask for.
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

    /// Collects the `needs:` tags of one task from turbo.json, its package and
    /// the tag rules.
    fn collect_caps(&self, id: &QueryTaskId) -> BTreeSet<CapName> {
        let package = TurboPackage::from(id.package.as_str());
        let own = self
            .run
            .task_definition(id)
            .map(|definition| definition.tags.clone())
            .unwrap_or_default();
        read_tag_needs(
            self.rules,
            &to_task_key(id),
            own,
            self.run.package_tags(&package),
        )
    }

    /// Collects a task's own needs and those of its listed prerequisites,
    /// transitively.
    fn collect_inherited(
        &self,
        own: &CapabilitiesByTask,
        id: &QueryTaskId,
    ) -> BTreeSet<CapName> {
        let mut seen = BTreeSet::from([id.clone()]);
        let mut todo = vec![id.clone()];
        let mut caps = BTreeSet::new();
        while let Some(next) = todo.pop() {
            caps.extend(own.get(&next).cloned().unwrap_or_default());
            let deps = self.run.task_dependencies(&next);
            let listed = deps
                .into_iter()
                .filter(|dep| self.listed.contains(&to_task_key(dep)));
            todo.extend(listed.filter(|dep| seen.insert(dep.clone())));
        }
        caps
    }
}
