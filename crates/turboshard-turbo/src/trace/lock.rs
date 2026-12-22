//! The installed packages a pnpm lockfile gives a package directory, which a
//! trace's `node_modules` reads are compared with.

use std::collections::BTreeSet;

use serde_json::Value;
use turborepo_lockfiles::{Package, PnpmLockfile, transitive_closure};

use super::head::HeadView;
use super::lock_key::LockKey;
use super::resolution::{PackageResolution, PackageVersion};
use crate::TurboError;

/// The sections of a manifest that declare packages to install.
const DEPENDENCY_SECTIONS: [&str; 3] =
    ["dependencies", "devDependencies", "optionalDependencies"];
/// The file name of a package manifest.
const MANIFEST_FILE: &str = "package.json";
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
    pub fn parse_lockfile(text: &str) -> Result<Self, TurboError> {
        PnpmLockfile::from_bytes(text.as_bytes())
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
            serde_json::from_str(&head.read_text(&path)?).ok()?;
        let declared = Self::list_declared(&manifest).collect();
        let importer = if directory.is_empty() { "." } else { directory };
        transitive_closure(&self.lockfile, importer, declared, true).ok()
    }

    /// Lists the packages a manifest asks the lockfile for, leaving out those
    /// that name a package of the repository.
    fn list_declared(
        manifest: &Value,
    ) -> impl Iterator<Item = (String, String)> + '_ {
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
    }

    /// Reads the name and version out of a lockfile key.
    fn read_installed(package: &Package) -> Option<PackageResolution> {
        LockKey::strip_peers(&package.key)
            .split_older_form()
            .or_else(|| LockKey::strip_peers(&package.key).split_current_form())
            .filter(|(name, version)| !name.is_empty() && !version.is_empty())
            .map(|(name, version)| {
                let suffix = package.key.split_once('(').map_or("", |p| p.1);
                PackageResolution {
                    name: name.to_owned(),
                    version: PackageVersion::with_patch(version, suffix),
                }
            })
    }
}

#[cfg(test)]
mod lock_tests;
