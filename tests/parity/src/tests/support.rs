//! Shared test code: the corpus, and the generated repositories.

use globwalk::TreeSnapshot;
use tempfile::tempdir;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{PackageManagerCheck, RequestedTask};

use crate::{
    Agreement, Comparison, FixtureTree, FixtureWorkspace, InputKey, Kind,
    Outcome, ParityCase, ParityError, Probe,
};

/// The corpus, which must build.
pub(super) fn corpus() -> Vec<ParityCase> {
    let cases = ParityCase::corpus();
    assert!(cases.is_ok(), "{cases:?}");
    cases.unwrap_or_default()
}

impl FixtureTree {
    /// Written as a repository, how the walks of `key` in `a` compare.
    pub(super) fn agreement(
        &self,
        key: InputKey,
    ) -> Result<Agreement, ParityError> {
        let directory = tempdir()?;
        let repo = directory.path().join("repo");
        self.write_to(&repo, &directory.path().join("outside"))?;
        let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
        let snapshot = TreeSnapshot::capture(&root)?;
        Comparison::new(root, &snapshot, "generated".to_owned())
            .key("packages/a", key)
    }

    /// The same tree with every link a file.
    pub(super) fn linkless(&self) -> Self {
        let mut tree = self.clone();
        tree.entries.iter_mut().for_each(|entry| {
            entry.kind = Kind::File;
        });
        tree
    }
}

impl FixtureWorkspace {
    /// Fails unless both walks hash `check` alike on the written workspace.
    pub(super) fn hashes(&self) -> Result<(), ParityError> {
        let directory = tempdir()?;
        let repo = self.write_to(directory.path())?;
        let probe = Probe::new(
            AbsoluteSystemPathBuf::try_from(repo.as_path())?,
            vec![RequestedTask::from("check".to_owned())],
            PackageManagerCheck::Skipped,
        );
        let case = format!("{self:?}");
        match probe.compare(&case)? {
            Outcome::Hashed => Ok(()),
            Outcome::BothFailed => Err(ParityError::BothFailed { case }),
        }
    }
}
