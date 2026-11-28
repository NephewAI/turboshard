//! One key walked in one package, and what the walks made of it.

use turbopath::AbsoluteSystemPathBuf;

use crate::{
    compare::WalkAgreement, error::ParityError, key::InputKey, walk::FoundPaths,
};

/// One key walked in one package, named for errors.
#[derive(Debug)]
pub(crate) struct WalkSubject<'a> {
    /// The repository.
    pub(crate) root: &'a AbsoluteSystemPathBuf,
    /// The case and package.
    pub(crate) label: String,
    /// The key.
    pub(crate) key: InputKey,
}

impl WalkSubject<'_> {
    /// Checks the full walk, then the snapshot's answer, against the disk.
    pub(crate) fn check_agreement(
        &self,
        disk: &FoundPaths,
        full: &FoundPaths,
        answer: Option<FoundPaths>,
    ) -> Result<WalkAgreement, ParityError> {
        self.check_same_files(disk, full)?;
        answer.map_or(Ok(WalkAgreement::Disk), |memory| {
            self.check_same_files(disk, &memory)?;
            Ok(WalkAgreement::Memory)
        })
    }

    /// Fails with the difference when the walks found different files.
    fn check_same_files(
        &self,
        disk: &FoundPaths,
        memory: &FoundPaths,
    ) -> Result<(), ParityError> {
        (disk == memory)
            .then_some(())
            .ok_or_else(|| ParityError::FilesDiffer {
                case: self.label.clone(),
                key: self.key.to_string(),
                only_disk: self.paths_only_in(disk, memory),
                only_memory: self.paths_only_in(memory, disk),
            })
    }

    /// The repo relative paths in `these` and not in `others`, sorted.
    fn paths_only_in(
        &self,
        these: &FoundPaths,
        others: &FoundPaths,
    ) -> Vec<String> {
        let root = self.root.as_str();
        let mut paths = these
            .difference(others)
            .map(|path| {
                path.as_str().strip_prefix(root).unwrap_or(path.as_str())
            })
            .map(str::to_owned)
            .collect::<Vec<_>>();
        paths.sort();
        paths
    }
}
