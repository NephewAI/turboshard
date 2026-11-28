use bolero_generator::{TypeGenerator, produce};

use super::failure::Failure;
use super::git::Git;
use super::package::FixturePackage;
use super::root_files::RootFiles;
use super::script::Script;
use super::written::Written;

mod expect;

/// A workspace of a few pnpm packages.
#[derive(Debug, Clone, TypeGenerator)]
pub(in crate::turbo) struct FixtureWorkspace {
    /// The packages, each depending on earlier ones.
    #[generator(produce::<Vec<_>>().with().len(1usize..=3))]
    packages: Vec<FixturePackage>,
}

impl FixtureWorkspace {
    /// The package names, from the case.
    fn names(&self, case: usize) -> Vec<String> {
        (0..self.packages.len())
            .map(|n| format!("c{case}-p{n}"))
            .collect()
    }

    /// Writes the workspace under a new temp dir and commits it.
    pub(in crate::turbo) fn write(&self) -> Result<Written, Failure> {
        let written = Written::mock_only()?;
        let root = written.dir.path();
        let names = self.names(written.case);
        RootFiles::write(root, &names)?;
        for (n, package) in self.packages.iter().enumerate() {
            package.write(root, n, &names)?;
        }
        Git::run(root, &["init", "-q", "-b", "main"])?;
        Git::commit(root)?;
        Ok(written)
    }

    /// The same workspace with every failing script passing.
    pub(in crate::turbo) fn passing(&self) -> Self {
        let pass = |script: Script| {
            if script == Script::Fail {
                Script::Pass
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
    pub(in crate::turbo) fn count(&self) -> usize {
        self.packages.len()
    }
}
