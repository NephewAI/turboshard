use bolero_generator::{TypeGenerator, produce};

use super::failure::TestFailure;
use super::git::GitFixture;
use super::package::FixturePackage;
use super::root_files::RootFiles;
use super::script::ScriptKind;
use super::written::WrittenWorkspace;

mod expect;

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct FixtureWorkspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    packages: Vec<FixturePackage>,
}

impl FixtureWorkspace {
    /// The package names, from the case.
    pub(crate) fn names(&self, case: usize) -> Vec<String> {
        (0..self.packages.len())
            .map(|n| format!("c{case}-p{n}"))
            .collect()
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(crate) fn write(&self) -> Result<WrittenWorkspace, TestFailure> {
        let written = WrittenWorkspace::mock_only()?;
        let root = written.dir.path();
        let names = self.names(written.case);
        RootFiles::write(root, &names)?;
        self.packages
            .iter()
            .enumerate()
            .try_for_each(|(n, package)| package.write(root, n, &names))?;
        GitFixture::run_git(root, &["init", "-q", "-b", "main"])?;
        GitFixture::commit(root)?;
        Ok(written)
    }

    /// The same workspace with every failing script passing.
    pub(crate) fn passing(&self) -> Self {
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
    pub(crate) fn count(&self) -> usize {
        self.packages.len()
    }
}
