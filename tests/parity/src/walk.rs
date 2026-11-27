//! The three ways one key's globs are walked.

use std::collections::HashSet;

use globwalk::{
    PACKAGE_CONFIG_INPUTS, PackageInput, Settings, TreeSnapshot, ValidatedGlob,
    WalkError, WalkType, globwalk_snapshot, globwalk_with_settings,
    snapshot_answer,
};
use turbopath::AbsoluteSystemPathBuf;

use crate::{error::ParityError, key::InputKey};

/// The files a walk found.
pub(crate) type Paths = HashSet<AbsoluteSystemPathBuf>;

/// A key's globs resolved for a package, split into includes and excludes.
#[derive(Debug)]
pub(crate) struct Globs {
    /// The globs that add files.
    includes: Vec<ValidatedGlob>,
    /// The globs that remove them.
    excludes: Vec<ValidatedGlob>,
}

impl Globs {
    /// Resolves `key` in `package`, a repo relative path, with config files.
    pub(crate) fn resolve(
        package: &str,
        key: InputKey,
    ) -> Result<Self, ParityError> {
        let raw = key.globs();
        let (excludes, includes): (Vec<_>, Vec<_>) = raw
            .iter()
            .map(String::as_str)
            .chain(PACKAGE_CONFIG_INPUTS.iter().copied())
            .map(|glob| PackageInput::resolve(package, glob))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| ParityError::Glob(error.to_string()))?
            .into_iter()
            .partition(PackageInput::is_exclusion);
        Ok(Self {
            includes: includes
                .into_iter()
                .map(PackageInput::into_glob)
                .collect(),
            excludes: excludes
                .into_iter()
                .map(PackageInput::into_glob)
                .collect(),
        })
    }
}

/// One repository's walks of one key's globs.
#[derive(Debug)]
pub(crate) struct Walker<'a> {
    /// The repository.
    root: &'a AbsoluteSystemPathBuf,
    /// Its snapshot.
    snapshot: &'a TreeSnapshot,
    /// The globs to walk.
    globs: Globs,
}

impl<'a> Walker<'a> {
    /// Walks `globs` from `root`, and from `snapshot` of it.
    pub(crate) fn new(
        root: &'a AbsoluteSystemPathBuf,
        snapshot: &'a TreeSnapshot,
        globs: Globs,
    ) -> Self {
        Self {
            root,
            snapshot,
            globs,
        }
    }

    /// The disk walk, as turbo's stock hashing does it.
    pub(crate) fn disk(&self) -> Result<Paths, WalkError> {
        globwalk_with_settings(
            self.root,
            &self.globs.includes,
            &self.globs.excludes,
            WalkType::Files,
            Settings::default().follow_links_within_base(),
        )
    }

    /// The snapshot's answer, or `None` when it falls back to the disk.
    pub(crate) fn answer(&self) -> Result<Option<Paths>, WalkError> {
        snapshot_answer(
            self.snapshot,
            self.root,
            &self.globs.includes,
            &self.globs.excludes,
            WalkType::Files,
            Settings::default().follow_links_within_base(),
        )
    }

    /// The snapshot's walk, falling back to the disk where it must.
    pub(crate) fn full(&self) -> Result<Paths, WalkError> {
        globwalk_snapshot(
            self.snapshot,
            self.root,
            &self.globs.includes,
            &self.globs.excludes,
            WalkType::Files,
            Settings::default().follow_links_within_base(),
        )
    }
}
