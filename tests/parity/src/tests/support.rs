//! Shared test code: the corpus, and the generated repositories.

use globwalk::TreeSnapshot;
use tempfile::tempdir;
use turbopath::AbsoluteSystemPathBuf;
use turboshard::turbo::graph::{PackageManagerCheck, RequestedTask};

use crate::{
    EntryKind, FixtureTree, FixtureWorkspace, HashOutcome, HashProbe, InputKey,
    ParityCase, ParityError, SnapshotComparison, WalkAgreement,
};

/// The corpus, which must build.
pub(super) fn build_corpus() -> Vec<ParityCase> {
    let cases = ParityCase::build_corpus();
    assert!(cases.is_ok(), "{cases:?}");
    cases.unwrap_or_default()
}

impl FixtureTree {
    /// Written as a repository, how the walks of `key` in `a` compare.
    pub(super) fn compare_walks(
        &self,
        key: InputKey,
    ) -> Result<WalkAgreement, ParityError> {
        let directory = tempdir()?;
        let repo = directory.path().join("repo");
        self.write_to(&repo, &directory.path().join("outside"))?;
        let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
        let snapshot = TreeSnapshot::capture(&root)?;
        SnapshotComparison::new(root, &snapshot, "generated".to_owned())
            .walk_key("packages/a", key)
    }

    /// The same tree with every link a file.
    pub(super) fn without_links(&self) -> Self {
        let mut tree = self.clone();
        tree.entries.iter_mut().for_each(|entry| {
            entry.kind = EntryKind::File;
        });
        tree
    }
}

impl FixtureWorkspace {
    /// Fails unless both walks hash `check` alike on the written workspace.
    pub(super) fn check_hashes(&self) -> Result<(), ParityError> {
        let directory = tempdir()?;
        let repo = self.write_to(directory.path())?;
        let probe = HashProbe::new(
            AbsoluteSystemPathBuf::try_from(repo.as_path())?,
            vec![RequestedTask::from("check".to_owned())],
            PackageManagerCheck::Skipped,
        );
        let case = format!("{self:?}");
        match probe.compare_case(&case)? {
            HashOutcome::Hashed => Ok(()),
            HashOutcome::BothFailed => Err(ParityError::BothFailed { case }),
        }
    }
}
