//! What a fixture workspace's graph should say: which tasks exist, which fail
//! and which an edit reaches.

use std::collections::BTreeSet;

use turboshard_plan::TaskKey;

use super::{FixtureWorkspace, ScriptKind};

/// Builds a task key from a package name and a task name.
fn build_task_key(package: &str, task: &str) -> TaskKey {
    TaskKey {
        package: package.into(),
        task: task.into(),
    }
}

impl FixtureWorkspace {
    /// Returns the failing tasks whose prerequisites all pass, which are the
    /// ones that fail when run.
    pub(crate) fn expected_failures(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.collect_package_names(case);
        let mut built: Vec<bool> = Vec::new();
        self.packages
            .iter()
            .enumerate()
            .flat_map(|(n, package)| {
                let name = names.get(n).cloned().unwrap_or_default();
                let deps_ok = package
                    .find_dependency_indices(n)
                    .iter()
                    .all(|dep| built.get(*dep).copied().unwrap_or(true));
                let build_ok = deps_ok && package.build != ScriptKind::Fail;
                built.push(build_ok);
                [
                    ("build", deps_ok && package.build == ScriptKind::Fail),
                    ("test", build_ok && package.test == ScriptKind::Fail),
                ]
                .into_iter()
                .filter(|(_, failed)| *failed)
                .map(move |(task, _)| build_task_key(&name, task))
            })
            .collect()
    }

    /// Returns every task that a package defines, by id.
    pub(crate) fn list_tasks(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.collect_package_names(case);
        self.packages
            .iter()
            .zip(&names)
            .flat_map(|(package, name)| {
                [("build", package.build), ("test", package.test)]
                    .into_iter()
                    .filter(|(_, kind)| *kind != ScriptKind::Missing)
                    .map(move |(task, _)| build_task_key(name, task))
            })
            .collect()
    }

    /// Reports whether package `at` defines a task.
    fn defines_tasks(&self, at: usize) -> bool {
        self.packages.get(at).is_some_and(|package| {
            package.build != ScriptKind::Missing
                || package.test != ScriptKind::Missing
        })
    }

    /// Returns package `at` and the packages that depend on it, transitively.
    pub(crate) fn collect_dependents(&self, at: usize) -> Vec<usize> {
        let mut reached = vec![at];
        let mut next = 0;
        while let Some(package) = reached.get(next).copied() {
            next = next.saturating_add(1);
            for (dependent, candidate) in self.packages.iter().enumerate() {
                if candidate
                    .find_dependency_indices(dependent)
                    .contains(&package)
                    && !reached.contains(&dependent)
                {
                    reached.push(dependent);
                }
            }
        }
        reached
    }

    /// Reports whether an edit to package `at` reaches a task that runs.
    pub(crate) fn reaches_a_task(&self, at: usize) -> bool {
        let reached = self.collect_dependents(at);
        reached
            .into_iter()
            .any(|package| self.defines_tasks(package))
    }
}
