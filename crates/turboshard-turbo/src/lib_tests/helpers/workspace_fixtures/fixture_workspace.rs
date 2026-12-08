//! A generated workspace of a few pnpm packages, and its variations.

use bolero_generator::{TypeGenerator, produce};

use super::fixture_package::FixturePackage;
use super::root_files::{TURBO_JSON, write_root_files};
use super::script_kind::ScriptKind;
use super::tag_kind::TagKind;
use super::written_workspace::WrittenWorkspace;
use crate::lib_tests::helpers::git_clone::{commit_all, run_git};
use crate::lib_tests::helpers::test_failure::TestFailure;

mod workspace_expectations;

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FixtureWorkspace {
    /// The packages, where each one depends on earlier ones only.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    packages: Vec<FixturePackage>,
}

impl FixtureWorkspace {
    /// Returns the package names, made unique by the case number.
    pub(crate) fn collect_package_names(&self, case: usize) -> Vec<String> {
        (0..self.packages.len())
            .map(|n| format!("c{case}-p{n}"))
            .collect()
    }

    /// Writes the workspace under a new temporary directory and commits it.
    pub(crate) fn write_workspace(
        &self,
    ) -> Result<WrittenWorkspace, TestFailure> {
        self.write_workspace_with(TURBO_JSON)
    }

    /// Writes the workspace with the given `turbo.json` and commits it.
    pub(crate) fn write_workspace_with(
        &self,
        turbo_json: &str,
    ) -> Result<WrittenWorkspace, TestFailure> {
        let written = WrittenWorkspace::create_empty()?;
        let root = written.dir.path();
        let names = self.collect_package_names(written.case);
        write_root_files(root, &names, turbo_json)?;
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

    /// Returns the same workspace with every failing script passing.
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

    /// Returns the same workspace with no dependencies and every script
    /// failing.
    pub(crate) fn with_independent_failures(&self) -> Self {
        let fail = |script: ScriptKind| {
            if script == ScriptKind::Missing {
                script
            } else {
                ScriptKind::Fail
            }
        };
        Self {
            packages: self
                .packages
                .iter()
                .map(|package| FixturePackage {
                    links: 0,
                    build: fail(package.build),
                    test: fail(package.test),
                    tags: package.tags,
                })
                .collect(),
        }
    }

    /// Returns a workspace of `count` packages that each pass `build` and
    /// `test`.
    pub(crate) fn with_package_count(count: usize) -> Self {
        let package = FixturePackage {
            links: 0,
            build: ScriptKind::Pass,
            test: ScriptKind::Pass,
            tags: TagKind::Absent,
        };
        Self {
            packages: vec![package; count],
        }
    }

    /// Returns the number of packages.
    pub(crate) fn package_count(&self) -> usize {
        self.packages.len()
    }
}
