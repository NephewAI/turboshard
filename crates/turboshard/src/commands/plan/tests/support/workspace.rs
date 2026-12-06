//! A generated workspace of a few pnpm packages.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, produce};

use super::package::{ScriptPresence, WorkspacePackage};
use crate::commands::tests::support::mock::MockCase;

/// The config every workspace shares.
pub(crate) const CONFIG: &str = concat!(
    "tasks: [build, test]\n",
    "pools: { box: { runs-on: ubuntu-latest } }\n",
);

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct PlanWorkspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub(super) packages: Vec<WorkspacePackage>,
}

impl PlanWorkspace {
    /// One package with both scripts.
    pub(crate) fn single_package() -> Self {
        let package = WorkspacePackage {
            links: 0,
            build: ScriptPresence::Pass,
            test: ScriptPresence::Pass,
        };
        Self {
            packages: vec![package],
        }
    }

    /// The same workspace with every script present.
    pub(crate) fn with_passing_tasks(&self) -> Self {
        let packages = self.packages.iter().map(|package| WorkspacePackage {
            links: package.links,
            build: ScriptPresence::Pass,
            test: ScriptPresence::Pass,
        });
        Self {
            packages: packages.collect(),
        }
    }

    /// The tasks with a script, for case number `case`.
    pub(crate) fn scripted_tasks(&self, case: usize) -> BTreeSet<String> {
        self.packages
            .iter()
            .enumerate()
            .flat_map(|(n, package)| {
                [("build", package.build), ("test", package.test)]
                    .map(|(name, script)| (n, name, script))
            })
            .filter(|(_, _, script)| *script == ScriptPresence::Pass)
            .map(|(n, name, _)| {
                format!("{}#{name}", MockCase(case).package_name(n))
            })
            .collect()
    }

    /// The package indexes package `at` depends on, directly or not.
    pub(crate) fn reach_from(&self, at: usize) -> BTreeSet<usize> {
        let mut seen = BTreeSet::new();
        let mut todo = vec![at];
        while let Some(next) = todo.pop() {
            let deps = self.packages.get(next).map(|p| p.find_deps_at(next));
            for dep in deps.into_iter().flatten() {
                if seen.insert(dep) {
                    todo.push(dep);
                }
            }
        }
        seen
    }

    /// How many packages there are.
    pub(crate) fn count_packages(&self) -> usize {
        self.packages.len()
    }
}
