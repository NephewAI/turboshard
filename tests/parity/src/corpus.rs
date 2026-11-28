//! The corpus: turbo's fixtures, its kitchen-sink and hand-built repos.

use globwalk::TreeSnapshot;
use tempfile::TempDir;
use turbopath::AbsoluteSystemPathBuf;

use crate::{
    compare::Comparison, error::ParityError, key::InputKey, layout::Layout,
    origin::Origin, probe::Probe, repo::commit_all,
};

/// One repository of the corpus, with the snapshot taken of it.
#[derive(Debug)]
pub struct ParityCase {
    /// The case's name.
    name: String,
    /// Holds the repository on disk until the case drops.
    _directory: TempDir,
    /// The repository.
    root: AbsoluteSystemPathBuf,
    /// The snapshot taken of it.
    snapshot: TreeSnapshot,
    /// The repo relative paths of its packages, the root's empty.
    packages: Vec<String>,
    /// Builds turbo's run through either walk.
    probe: Probe,
}

impl std::fmt::Display for ParityCase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.name)
    }
}

impl ParityCase {
    /// Every case of the corpus, each written to a directory of its own.
    pub fn corpus() -> Result<Vec<Self>, ParityError> {
        Origin::all().into_iter().map(Self::new).collect()
    }

    /// Writes `origin`'s repository, commits it and snapshots it.
    fn new(origin: Origin) -> Result<Self, ParityError> {
        let directory = tempfile::tempdir()?;
        let repo = directory.path().join("repo");
        origin.write_to(&repo, &directory.path().join("outside"))?;
        commit_all(&repo)?;
        let root = AbsoluteSystemPathBuf::try_from(repo.as_path())?;
        let layout = Layout::of(&repo)?;
        Ok(Self {
            name: origin.name().to_owned(),
            snapshot: TreeSnapshot::capture(&root)?,
            probe: Probe::new(
                root.clone(),
                layout.tasks,
                origin.package_manager(),
            ),
            _directory: directory,
            root,
            packages: layout.packages,
        })
    }

    /// Walks the battery in every package both ways, expecting some memory.
    pub fn walks(&self) -> Result<(), ParityError> {
        let comparison = Comparison::new(
            self.root.clone(),
            &self.snapshot,
            self.name.clone(),
        );
        let keys = InputKey::battery();
        let from_memory = comparison.packages(&self.packages, &keys)?;
        (from_memory > 0).then_some(()).ok_or_else(|| {
            ParityError::NothingFromMemory {
                case: self.name.clone(),
            }
        })
    }

    /// Builds turbo's run both ways and compares every task's hash.
    pub fn hashes(&self) -> Result<(), ParityError> {
        self.probe.compare(&self.name).map(drop)
    }
}
