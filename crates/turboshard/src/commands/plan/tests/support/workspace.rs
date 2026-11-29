//! A generated workspace of a few pnpm packages.

use std::collections::BTreeSet;

use bolero_generator::{TypeGenerator, produce};

use super::package::{Package, Script};

/// The config every workspace shares.
pub(in crate::commands::plan::tests) const CONFIG: &str = concat!(
    "version: 1\n",
    "turbo: { tasks: [build, test] }\n",
    "pools: { box: { runs-on: ubuntu-latest } }\n",
);

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(in crate::commands::plan::tests) struct Workspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    pub(super) packages: Vec<Package>,
}

impl Workspace {
    /// One package with both scripts.
    pub(in crate::commands::plan::tests) fn single() -> Self {
        let package = Package {
            links: 0,
            build: Script::Pass,
            test: Script::Pass,
        };
        Self {
            packages: vec![package],
        }
    }

    /// The same workspace with every script present.
    pub(in crate::commands::plan::tests) fn passing(&self) -> Self {
        let packages = self.packages.iter().map(|package| Package {
            links: package.links,
            build: Script::Pass,
            test: Script::Pass,
        });
        Self {
            packages: packages.collect(),
        }
    }

    /// The tasks with a script, for case number `case`.
    pub(in crate::commands::plan::tests) fn scripted(
        &self,
        case: usize,
    ) -> BTreeSet<String> {
        self.packages
            .iter()
            .enumerate()
            .flat_map(|(n, package)| {
                [("build", package.build), ("test", package.test)]
                    .map(|(name, script)| (n, name, script))
            })
            .filter(|(_, _, script)| *script == Script::Pass)
            .map(|(n, name, _)| format!("c{case}-p{n}#{name}"))
            .collect()
    }

    /// The package indexes package `at` depends on, directly or not.
    pub(in crate::commands::plan::tests) fn reach(
        &self,
        at: usize,
    ) -> BTreeSet<usize> {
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
    pub(in crate::commands::plan::tests) fn count(&self) -> usize {
        self.packages.len()
    }
}
