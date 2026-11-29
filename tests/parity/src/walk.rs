//! One key walked three ways in one package, and what the walks made of it.

use std::collections::HashSet;

use globwalk::{
    PACKAGE_CONFIG_INPUTS, PackageInput, Settings, TreeSnapshot, ValidatedGlob,
    WalkError, WalkType, globwalk_snapshot, globwalk_with_settings,
    snapshot_answer,
};
use turbopath::AbsoluteSystemPathBuf;

use crate::{compare::WalkAgreement, error::ParityError, key::InputKey};

/// The files a walk found.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FoundPaths(HashSet<AbsoluteSystemPathBuf>);

impl FoundPaths {
    /// The repo relative paths here and not in `others`, sorted.
    fn only_here(&self, root: &str, others: &Self) -> Vec<String> {
        let mut paths = (self.0.difference(&others.0))
            .map(|path| {
                path.as_str().strip_prefix(root).unwrap_or(path.as_str())
            })
            .map(str::to_owned)
            .collect::<Vec<_>>();
        paths.sort();
        paths
    }
}

/// One repository's walks of one key's globs in one package.
#[derive(Debug)]
pub(crate) struct KeyWalker<'a> {
    /// The repository.
    root: &'a AbsoluteSystemPathBuf,
    /// Its snapshot.
    snapshot: &'a TreeSnapshot,
    /// The globs that add files.
    includes: Vec<ValidatedGlob>,
    /// The globs that remove them.
    excludes: Vec<ValidatedGlob>,
    /// The case and package, named for errors.
    label: String,
    /// The key.
    key: InputKey,
}

impl<'a> KeyWalker<'a> {
    /// Resolves `key` in `package`, a repo relative path, with config files.
    pub(crate) fn new(
        root: &'a AbsoluteSystemPathBuf,
        snapshot: &'a TreeSnapshot,
        (case, package): (&str, &str),
        key: InputKey,
    ) -> Result<Self, ParityError> {
        let raw = key.as_globs();
        let globs = raw.iter().map(String::as_str);
        let globs = globs.chain(PACKAGE_CONFIG_INPUTS.iter().copied());
        let (excludes, includes): (Vec<_>, Vec<_>) = globs
            .map(|glob| PackageInput::resolve(package, glob))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| ParityError::Setup(error.to_string()))?
            .into_iter()
            .partition(PackageInput::is_exclusion);
        Ok(Self {
            root,
            snapshot,
            includes: includes
                .into_iter()
                .map(PackageInput::into_glob)
                .collect(),
            excludes: excludes
                .into_iter()
                .map(PackageInput::into_glob)
                .collect(),
            label: format!("{case} / {package:?}"),
            key,
        })
    }

    /// The disk walk, as turbo's stock hashing does it.
    fn walk_disk(&self) -> Result<FoundPaths, WalkError> {
        let settings = Settings::default().follow_links_within_base();
        let (root, with, without) = (self.root, &self.includes, &self.excludes);
        globwalk_with_settings(root, with, without, WalkType::Files, settings)
            .map(FoundPaths)
    }

    /// The snapshot's answer, or `None` when it falls back to the disk.
    fn walk_snapshot(&self) -> Result<Option<FoundPaths>, WalkError> {
        let settings = Settings::default().follow_links_within_base();
        let (root, with, without) = (self.root, &self.includes, &self.excludes);
        let (snapshot, kind) = (self.snapshot, WalkType::Files);
        snapshot_answer(snapshot, root, with, without, kind, settings)
            .map(|answer| answer.map(FoundPaths))
    }

    /// The snapshot's walk, falling back to the disk where it must.
    fn walk_full(&self) -> Result<FoundPaths, WalkError> {
        let settings = Settings::default().follow_links_within_base();
        let (root, with, without) = (self.root, &self.includes, &self.excludes);
        let (snapshot, kind) = (self.snapshot, WalkType::Files);
        globwalk_snapshot(snapshot, root, with, without, kind, settings)
            .map(FoundPaths)
    }

    /// Checks the full walk, then the snapshot's answer, against the disk.
    pub(crate) fn compare_walks(&self) -> Result<WalkAgreement, ParityError> {
        match (self.walk_disk(), self.walk_snapshot(), self.walk_full()) {
            (Ok(disk), Ok(answer), Ok(full)) => {
                self.check_same_files(&disk, &full)?;
                answer.map_or(Ok(WalkAgreement::Disk), |memory| {
                    self.check_same_files(&disk, &memory)?;
                    Ok(WalkAgreement::Memory)
                })
            }
            (Err(a), Err(b), Err(c))
                if a.to_string() == b.to_string()
                    && a.to_string() == c.to_string() =>
            {
                Ok(WalkAgreement::Disk)
            }
            (Err(error), _, _) | (_, Err(error), _) | (_, _, Err(error)) => {
                Err(error.into())
            }
        }
    }

    /// Fails with the difference when the walks found different files.
    fn check_same_files(
        &self,
        disk: &FoundPaths,
        memory: &FoundPaths,
    ) -> Result<(), ParityError> {
        let root = self.root.as_str();
        (disk == memory).then_some(()).ok_or_else(|| {
            let (label, key) = (&self.label, self.key);
            let only_disk = disk.only_here(root, memory);
            let only_memory = memory.only_here(root, disk);
            ParityError::Disagree(format!(
                "{label}: {key}\nonly on disk: {only_disk:?}\n\
                 only in memory: {only_memory:?}"
            ))
        })
    }
}
