//! The installed packages a pnpm lockfile gives a package directory, which a
//! trace's `node_modules` reads are compared with.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use turborepo_lockfiles::{Package, PnpmLockfile, transitive_closure};

use super::head::HeadView;
use super::manifest::MANIFEST_FILE;
use super::resolution::{PackageResolution, PackageVersion};
use crate::TurboError;

/// The sections of a manifest that declare packages to install.
const DEPENDENCY_SECTIONS: [&str; 3] =
    ["dependencies", "devDependencies", "optionalDependencies"];
/// The specifier prefixes that name a package of the repository, not one the
/// lockfile resolves.
const INTERNAL_SPECIFIERS: [&str; 3] = ["workspace:", "link:", "file:"];

/// # Lock Closures
///
/// A parsed `pnpm-lock.yaml`, which answers what a package directory installs.
/// It is parsed with turbo's lockfile crate and reads no `node_modules`.
#[derive(Debug)]
pub struct LockClosures {
    /// The parsed lockfile.
    lockfile: PnpmLockfile,
}

impl LockClosures {
    /// # Parse Lockfile
    ///
    /// Parses the text of a `pnpm-lock.yaml`.
    pub fn parse_lockfile(text: &[u8]) -> Result<Self, TurboError> {
        PnpmLockfile::from_bytes(text)
            .map(|lockfile| Self { lockfile })
            .map_err(|error| TurboError::Lockfile(error.to_string()))
    }

    /// # Find Installed Packages
    ///
    /// Lists the package versions that the packages in `directories` install,
    /// each with what it depends on in turn. The directories are a task's
    /// package and the packages of the repository it depends on; each
    /// manifest is read from `head`.
    #[must_use]
    pub fn find_installed<H: HeadView>(
        &self,
        head: &H,
        directories: &[&str],
    ) -> BTreeSet<PackageResolution> {
        directories
            .iter()
            .filter_map(|directory| self.close_directory(head, directory))
            .flatten()
            .filter_map(|package| Self::read_installed(&package))
            .collect()
    }

    /// Resolves what one directory's manifest declares, with everything those
    /// packages depend on.
    fn close_directory<H: HeadView>(
        &self,
        head: &H,
        directory: &str,
    ) -> Option<std::collections::HashSet<Package>> {
        let path = super::ignored::join_child(directory, MANIFEST_FILE);
        let manifest: Value =
            serde_json::from_slice(&head.read_text(&path)?).ok()?;
        let declared = Self::list_declared(&manifest);
        let importer = if directory.is_empty() { "." } else { directory };
        transitive_closure(&self.lockfile, importer, declared, true).ok()
    }

    /// Lists the packages a manifest asks the lockfile for, leaving out those
    /// that name a package of the repository.
    fn list_declared(manifest: &Value) -> BTreeMap<String, String> {
        DEPENDENCY_SECTIONS
            .iter()
            .filter_map(|section| manifest.get(*section)?.as_object())
            .flatten()
            .filter_map(|(name, specifier)| {
                let specifier = specifier.as_str()?;
                (!INTERNAL_SPECIFIERS
                    .iter()
                    .any(|prefix| specifier.starts_with(prefix)))
                .then(|| (name.clone(), specifier.to_owned()))
            })
            .collect()
    }

    /// Reads the name and version out of a lockfile key such as
    /// `/react@18.2.0(x@1)` or `react@18.2.0`, or the older
    /// `/react/18.2.0_x@1`.
    fn read_installed(package: &Package) -> Option<PackageResolution> {
        let bare = package.key.strip_prefix('/').unwrap_or(&package.key);
        let bare = bare.split('(').next().unwrap_or(bare);
        let older = bare.rsplit_once('/').filter(|(name, version)| {
            version.starts_with(|ch: char| ch.is_ascii_digit())
                && !name.chars().skip(1).any(|ch| ch == '@')
        });
        let (name, version) = older
            .map(|(name, version)| (name, version.split('_').next()))
            .or_else(|| {
                let (at, _) =
                    bare.char_indices().skip(1).find(|(_, ch)| *ch == '@')?;
                Some((bare.get(..at)?, bare.get(at.saturating_add(1)..)))
            })?;
        let version = version?;
        (!name.is_empty() && !version.is_empty()).then(|| PackageResolution {
            name: name.to_owned(),
            version: PackageVersion(version.to_owned()),
        })
    }
}

#[cfg(test)]
mod lock_tests;
