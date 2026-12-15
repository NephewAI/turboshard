//! Reads the packages of a built turbo run: where they are, what they depend
//! on and which files their tasks read outside them.

use std::collections::{BTreeMap, BTreeSet};

use turborepo_query_api::{QueryRun, QueryTaskId};
use turborepo_repository::package_graph::{
    PackageName as TurboPackage, PackageNode,
};
use turborepo_run::Run;
use turboshard_plan::{PackageName, SparsePattern, TaskKey, WorkspaceLayout};

use super::outside_inputs::PackageInputs;
use super::to_task_key;

/// A built turbo run together with the names of its packages: the real ones
/// and those that have tasks, such as the root.
pub(super) struct WorkspaceReader<'a> {
    /// The built turbo run to read from.
    run: &'a Run,
    /// The name of every package to read.
    names: BTreeSet<String>,
}

impl<'a> WorkspaceReader<'a> {
    /// Reads the real packages of the run's graph and the packages of its
    /// tasks.
    pub(super) fn new(run: &'a Run) -> Self {
        let real = run.pkg_dep_graph().real_package_names();
        let tasked = run.task_ids().into_iter().map(|id| id.package);
        Self {
            run,
            names: real.map(str::to_owned).chain(tasked).collect(),
        }
    }

    /// Reads where the packages are, what they depend on, and the files that
    /// each task reads outside its package.
    pub(super) fn read_layout(&self) -> WorkspaceLayout {
        let dirs = self.read_dirs();
        WorkspaceLayout {
            reads: self.read_outside_inputs(&dirs),
            deps: self.read_deps(),
            dirs,
        }
    }

    /// Reads the directory of each package, relative to the repository root;
    /// the root package's is an empty string.
    fn read_dirs(&self) -> BTreeMap<PackageName, String> {
        let graph = self.run.pkg_dep_graph();
        let placed = self.names.iter().filter_map(|name| {
            let dir = graph.package_dir(&name.as_str().into())?;
            Some((PackageName::from(name.as_str()), dir.to_string()))
        });
        placed.collect()
    }

    /// Reads the workspace packages that each package depends on directly,
    /// leaving out the packages that have none.
    fn read_deps(&self) -> BTreeMap<PackageName, Vec<PackageName>> {
        let graph = self.run.pkg_dep_graph();
        let wanted = self.names.iter().map(|name| {
            let node = PackageNode::Workspace(name.as_str().into());
            let found = graph.immediate_dependencies(&node);
            let own = found.into_iter().flatten().filter_map(|dep| match dep {
                PackageNode::Workspace(TurboPackage::Other(other)) => {
                    Some(PackageName::from(other.as_str()))
                }
                _ => None,
            });
            let sorted: BTreeSet<PackageName> = own.collect();
            (PackageName::from(name.as_str()), sorted)
        });
        let listed = wanted.filter(|(_, own)| !own.is_empty());
        listed
            .map(|(name, own)| (name, own.into_iter().collect()))
            .collect()
    }

    /// Reads the patterns of the files that each task's inputs name outside its
    /// package, leaving out the tasks that have none.
    fn read_outside_inputs(
        &self,
        dirs: &BTreeMap<PackageName, String>,
    ) -> BTreeMap<TaskKey, Vec<SparsePattern>> {
        let tasks = self.run.task_ids().into_iter();
        let found = tasks.filter_map(|id| {
            let dir = dirs.get(&PackageName::from(id.package.as_str()))?;
            let inputs = &self.run.task_definition(&id)?.inputs;
            let patterns =
                PackageInputs { dir, inputs }.list_outside_patterns();
            Some((id, patterns))
        });
        found
            .filter(|(_, patterns)| !patterns.is_empty())
            .map(|(id, patterns): (QueryTaskId, _)| {
                (to_task_key(&id), patterns)
            })
            .collect()
    }
}
