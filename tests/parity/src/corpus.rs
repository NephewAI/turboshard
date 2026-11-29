//! The corpus: turbo's fixtures, its kitchen-sink and hand-built repos.

use globwalk::TreeSnapshot;
use turbopath::AbsoluteSystemPathBuf;

use crate::{
    compare::SnapshotComparison, error::ParityError, key::InputKey,
    layout::RepoLayout, origin::CaseOrigin, probe::HashProbe, repo::commit_all,
    scratch::ScratchDirectory,
};

/// One repository of the corpus, with the snapshot taken of it.
#[derive(Debug)]
pub struct ParityCase {
    /// The case's name.
    name: String,
    /// Holds the repository on disk until the case drops.
    _scratch: ScratchDirectory,
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// The snapshot taken of it.
    snapshot: TreeSnapshot,
    /// The repo relative paths of its packages, the root's empty.
    packages: Vec<String>,
    /// Builds turbo's run through either walk.
    probe: HashProbe,
}

impl std::fmt::Display for ParityCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl ParityCase {
    /// Every case of the corpus, each written to a directory of its own.
    pub fn build_corpus() -> Result<Vec<Self>, ParityError> {
        CaseOrigin::all_origins()
            .into_iter()
            .map(Self::new)
            .collect()
    }

    /// Writes `origin`'s repository, commits it and snapshots it.
    fn new(origin: CaseOrigin) -> Result<Self, ParityError> {
        let scratch = ScratchDirectory::new()?;
        let repo = scratch.repo_path();
        origin.write_to(&repo)?;
        commit_all(&repo)?;
        let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
        let layout = RepoLayout::find_in_repo(&repo)?;
        Ok(Self {
            name: origin.case_name().to_owned(),
            snapshot: TreeSnapshot::capture(&root)?,
            probe: HashProbe::new(
                root.clone(),
                layout.tasks,
                origin.package_manager(),
            ),
            _scratch: scratch,
            root,
            packages: layout.packages,
        })
    }

    /// Walks the battery in every package both ways, expecting some memory.
    pub fn check_walks(&self) -> Result<(), ParityError> {
        let comparison = SnapshotComparison::new(
            self.root.clone(),
            &self.snapshot,
            self.name.clone(),
        );
        let keys = InputKey::build_battery();
        let from_memory = comparison.walk_packages(&self.packages, &keys)?;
        (from_memory > 0).then_some(()).ok_or_else(|| {
            ParityError::Disagree(format!(
                "{}: the snapshot answered nothing from memory",
                self.name
            ))
        })
    }

    /// Builds turbo's run both ways and compares every task's hash.
    pub fn check_hashes(&self) -> Result<(), ParityError> {
        self.probe.compare_case(&self.name).map(drop)
    }
}
