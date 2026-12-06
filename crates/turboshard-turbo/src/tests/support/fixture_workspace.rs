use bolero_generator::{TypeGenerator, produce};

use super::fixture_package::FixturePackage;
use super::git_clone::{commit_all, run_git};
use super::root_files::{TURBO_JSON, write_root_files};
use super::script_kind::ScriptKind;
use super::test_failure::TestFailure;
use super::written_workspace::WrittenWorkspace;

mod workspace_expectations;

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FixtureWorkspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    packages: Vec<FixturePackage>,
}

impl FixtureWorkspace {
    /// The package names, from the case.
    pub(crate) fn collect_package_names(&self, case: usize) -> Vec<String> {
        (0..self.packages.len())
            .map(|n| format!("c{case}-p{n}"))
            .collect()
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(crate) fn write_workspace(
        &self,
    ) -> Result<WrittenWorkspace, TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let root = written.dir.path();
        let names = self.collect_package_names(written.case);
        write_root_files(root, &names, TURBO_JSON)?;
        self.packages
            .iter()
            .enumerate()
            .try_for_each(|(n, package)| {
                package.write_package_dir(root, n, &names)
            })?;
        run_git(root, &["init", "-q", "-b", "main"])?;
        commit_all(root)?;
        Ok(written)
    }

    /// The same workspace with every failing script passing.
    pub(crate) fn with_passing_tasks(&self) -> Self {
        let pass = |script: ScriptKind| {
            if script == ScriptKind::Fail {
                ScriptKind::Pass
            } else {
                script
            }
        };
        Self {
            packages: self
                .packages
                .iter()
                .map(|package| FixturePackage {
                    links: package.links,
                    build: pass(package.build),
                    test: pass(package.test),
                    tags: package.tags,
                })
                .collect(),
        }
    }

    /// How many packages there are.
    pub(crate) fn package_count(&self) -> usize {
        self.packages.len()
    }
}
