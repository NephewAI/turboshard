//! One key walked in one package, and what the walks made of it.

use turbopath::AbsoluteSystemPathBuf;

use crate::{
    compare::Agreement, error::ParityError, key::InputKey, walk::Paths,
};

/// One key walked in one package, named for errors.
#[derive(Debug)]
pub(crate) struct Subject<'a> {
    /// The repository.
    pub(crate) root: &'a AbsoluteSystemPathBuf,
    /// The case and package.
    pub(crate) label: String,
    /// The key.
    pub(crate) key: InputKey,
}

impl Subject<'_> {
    /// Checks the full walk, then the snapshot's answer, against the disk.
    pub(crate) fn agree(
        &self,
        disk: &Paths,
        full: &Paths,
        answer: Option<Paths>,
    ) -> Result<Agreement, ParityError> {
        self.same(disk, full)?;
        answer.map_or(Ok(Agreement::Disk), |memory| {
            self.same(disk, &memory)?;
            Ok(Agreement::Memory)
        })
    }

    /// Fails with the difference when the walks found different files.
    fn same(&self, disk: &Paths, memory: &Paths) -> Result<(), ParityError> {
        (disk == memory)
            .then_some(())
            .ok_or_else(|| ParityError::FilesDiffer {
                case: self.label.clone(),
                key: self.key.to_string(),
                only_disk: self.only(disk, memory),
                only_memory: self.only(memory, disk),
            })
    }

    /// The repo relative paths in `these` and not in `others`, sorted.
    fn only(&self, these: &Paths, others: &Paths) -> Vec<String> {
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
