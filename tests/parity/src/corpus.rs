//! The corpus: turbo's fixtures, its kitchen-sink and hand-built repos.

use globwalk::TreeSnapshot;
use turbopath::AbsoluteSystemPathBuf;

use crate::{
    compare::SnapshotComparison,
    error::ParityError,
    key::InputKey,
    layout::RepoLayout,
    origin::CaseOrigin,
    probe::HashProbe,
    repo::commit_all,
    scratch::ScratchDirectory,
    sparse::{SparseOutcome, SparseProbe},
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
    /// Builds turbo's run in sparse clones.
    sparse: SparseProbe,
}

impl std::fmt::Display for ParityCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl ParityCase {
    /// The names of the corpus's cases.
    #[must_use]
    pub fn corpus_names() -> Vec<&'static str> {
        CaseOrigin::all_origins()
            .into_iter()
            .map(CaseOrigin::case_name)
            .collect()
    }

    /// The corpus's case called `name`, written to a directory of its own.
    pub fn build_named(name: &str) -> Result<Self, ParityError> {
        CaseOrigin::all_origins()
            .into_iter()
            .find(|origin| origin.case_name() == name)
            .ok_or_else(|| ParityError::Setup(format!("no case named {name}")))
            .and_then(Self::new)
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
            sparse: SparseProbe::new(root.clone(), layout.tasks.clone()),
            probe: HashProbe::new(root.clone(), layout.tasks),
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

    /// Builds turbo's run in sparse clones of the case and compares the hashes
    /// that each clone's set of patterns serves with the full clone's.
    pub fn check_sparse_hashes(&self) -> Result<SparseOutcome, ParityError> {
        self.sparse.compare_sparse(&self.name)
    }
}
