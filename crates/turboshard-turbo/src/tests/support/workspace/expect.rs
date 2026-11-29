use std::collections::BTreeSet;

use turboshard_plan::TaskKey;

use super::{FixtureWorkspace, ScriptKind};

/// A task id from its parts.
fn key(package: &str, task: &str) -> TaskKey {
    TaskKey {
        package: package.into(),
        task: task.into(),
    }
}

impl FixtureWorkspace {
    /// The failing tasks whose prerequisites all pass, which fail when run.
    pub(crate) fn expected_failures(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.names(case);
        let mut built: Vec<bool> = Vec::new();
        let mut failed = BTreeSet::new();
        for (n, package) in self.packages.iter().enumerate() {
            let name = names.get(n).cloned().unwrap_or_default();
            let deps_ok = package
                .deps(n)
                .iter()
                .all(|dep| built.get(*dep).copied().unwrap_or(true));
            let build_ok = deps_ok && package.build != ScriptKind::Fail;
            if deps_ok && package.build == ScriptKind::Fail {
                failed.insert(key(&name, "build"));
            }
            if build_ok && package.test == ScriptKind::Fail {
                failed.insert(key(&name, "test"));
            }
            built.push(build_ok);
        }
        failed
    }

    /// Every task a package defines, by id.
    pub(crate) fn tasks(&self, case: usize) -> BTreeSet<TaskKey> {
        let names = self.names(case);
        let mut tasks = BTreeSet::new();
        for (package, name) in self.packages.iter().zip(&names) {
            if package.build != ScriptKind::Missing {
                tasks.insert(key(name, "build"));
            }
            if package.test != ScriptKind::Missing {
                tasks.insert(key(name, "test"));
            }
        }
        tasks
    }

    /// Whether package `at` defines a task.
    fn defines_tasks(&self, at: usize) -> bool {
        self.packages.get(at).is_some_and(|package| {
            package.build != ScriptKind::Missing
                || package.test != ScriptKind::Missing
        })
    }

    /// Whether an edit to package `at` reaches a task that runs.
    pub(crate) fn reaches_a_task(&self, at: usize) -> bool {
        let mut reached = vec![at];
        let mut next = 0;
        while let Some(package) = reached.get(next).copied() {
            next = next.saturating_add(1);
            for (dependent, candidate) in self.packages.iter().enumerate() {
                if candidate.deps(dependent).contains(&package)
                    && !reached.contains(&dependent)
                {
                    reached.push(dependent);
                }
            }
        }
        reached
            .into_iter()
            .any(|package| self.defines_tasks(package))
    }
}
