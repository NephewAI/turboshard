//! The tasks of a package and what a sparse checkout for them holds.

use std::collections::BTreeSet;

use turboshard_plan::{PackageShare, SparseCheckout, TaskKey};
use turboshard_turbo::LoadedGraph;

/// The files that turbo and the package managers read in every clone.
const MANIFESTS: [&str; 10] = [
    "/package.json",
    "/**/package.json",
    "/turbo.json",
    "/**/turbo.json",
    "/**/turbo.jsonc",
    "/pnpm-workspace.yaml",
    "/pnpm-lock.yaml",
    "/package-lock.json",
    "/yarn.lock",
    "/.gitignore",
];

/// How many packages of a case get a sparse clone.
const MOST_PACKAGES: usize = 3;

/// A package's tasks, the tasks they wait for, and the patterns a job that runs
/// them checks out.
#[derive(Debug, Clone)]
pub(crate) struct PackageSet {
    /// Every task the clone's hashes are compared for.
    pub(crate) tasks: BTreeSet<TaskKey>,
    /// The sparse-checkout patterns.
    pub(crate) patterns: Vec<String>,
}

impl PackageSet {
    /// Lists the sets of the first packages of `graph` that do not need the
    /// whole repository, with `global` as extra base patterns.
    pub(crate) fn list_sets(
        graph: &LoadedGraph,
        global: &[String],
    ) -> Vec<Self> {
        let base = MANIFESTS.map(String::from).into_iter();
        let base = base.chain(global.iter().cloned());
        let rules = SparseCheckout {
            base: base.filter_map(|text| text.try_into().ok()).collect(),
            max_share: PackageShare::WHOLE,
            ..SparseCheckout::default()
        };
        let keys = graph.graph.tasks.iter().map(|(key, _)| key);
        let names: BTreeSet<String> = keys
            .map(|key| key.package.to_string())
            .filter(|name| name != "//")
            .collect();
        names
            .into_iter()
            .take(MOST_PACKAGES)
            .filter_map(|name| {
                let own = graph.graph.tasks.iter().map(|(key, _)| key);
                let own = own.filter(|key| key.package.to_string() == name);
                let tasks = Self::collect_closure(graph, own.cloned());
                let refs: BTreeSet<&TaskKey> = tasks.iter().collect();
                let set = rules.list_patterns(&graph.packages, &refs)?;
                Some(Self {
                    patterns: set.into_iter().collect(),
                    tasks,
                })
            })
            .collect()
    }

    /// Collects the tasks and every task that they wait for.
    fn collect_closure(
        graph: &LoadedGraph,
        roots: impl Iterator<Item = TaskKey>,
    ) -> BTreeSet<TaskKey> {
        let tasks = &graph.graph.tasks;
        let mut seen = BTreeSet::new();
        let mut work: Vec<TaskKey> = roots.collect();
        while let Some(id) = work.pop() {
            if seen.insert(id.clone()) {
                let found = tasks.find_task(&id).into_iter();
                let waited = found.flat_map(|task| &task.deps);
                let keys = waited.filter_map(|dep| tasks.get(dep.0));
                work.extend(keys.map(|(key, _)| key.clone()));
            }
        }
        seen
    }
}
