//! A link a task looked for, and where it looked.

use std::path::{Component, Path, PathBuf};

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

use super::lock_edges::LockEdges;
use super::lookup::EVERY_NAME;
use super::repo_path::RepoPath;
use super::resolution::PackageResolution;

/// # Link Base
///
/// The `node_modules` directory a recorded link lies in, named so that
/// another commit's lockfile can answer for it.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
pub enum LinkBase {
    /// The one of this repository-relative directory, empty for the root.
    Importer(String),
    /// The one beside the package of this snapshot key.
    Snapshot(String),
    /// The one pnpm hoists packages into.
    Hoisted,
    /// The same one, for a link in it that leads where pnpm's rule for picking
    /// among the lockfile's instances of the name says, or to a package of the
    /// workspace.
    HoistedChoice,
    /// All of them at once, for a link whose target pnpm picks from the whole
    /// lockfile and that no entry of it names.
    WholeLockfile,
}

/// What the version of a link to a package of the workspace begins with, before
/// the package's directory.
pub(super) const LINKED: &str = "link:";

impl LinkBase {
    /// The directory that the `link:` versions declared there start from,
    /// relative to the root.
    pub(super) fn link_origin(&self) -> &str {
        match self {
            Self::Importer(directory) => directory,
            Self::Snapshot(_)
            | Self::Hoisted
            | Self::HoistedChoice
            | Self::WholeLockfile => "",
        }
    }

    /// The directory in the repository that the relative `path` of a `link:`
    /// version declared there leads to.
    pub(super) fn resolve_link(&self, path: &str) -> RepoPath {
        let joined = Path::new(self.link_origin()).join(path);
        let walked = joined.components().fold(
            PathBuf::new(),
            |walked, part| match part {
                Component::ParentDir => {
                    walked.parent().map(Path::to_path_buf).unwrap_or_default()
                }
                Component::Normal(name) => walked.join(name),
                Component::CurDir
                | Component::RootDir
                | Component::Prefix(_) => walked,
            },
        );
        RepoPath(walked.to_string_lossy().into_owned())
    }

    /// Whether pnpm may link names there that the lockfile does not declare.
    pub(super) fn is_open(&self) -> bool {
        matches!(self, Self::Hoisted) || *self == Self::Importer(String::new())
    }
}

/// # Link Read
///
/// A link the task looked for, with what the lockfile said of it then.
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    TypeGenerator,
)]
pub struct LinkRead {
    /// Where the task looked.
    pub from: LinkBase,
    /// The name it looked for, `*` for all, `@scope/*` for a scope, or `.bin`
    /// for the programs of what is declared there.
    pub name: String,
    /// The lockfile's answer, or `None` when nothing is declared there.
    pub answer: Option<String>,
}

impl LinkRead {
    /// A look that only the whole lockfile answers for.
    pub(super) fn from_lockfile(edges: &LockEdges) -> Self {
        let from = LinkBase::WholeLockfile;
        Self {
            answer: edges.answer_lookup(&from, EVERY_NAME),
            name: EVERY_NAME.to_owned(),
            from,
        }
    }

    /// A look at the hoisted link `name` that leads to the workspace's package
    /// in `directory`.
    pub(super) fn from_package(name: &str, directory: &str) -> Self {
        Self {
            from: LinkBase::HoistedChoice,
            name: name.to_owned(),
            answer: Some(format!("{LINKED}{directory}")),
        }
    }

    /// Lists the keys of the instances that the link leads to for as long as
    /// its answer stays the same. An answer that lists several instances of a
    /// name does not say which one, so it leads to none.
    pub(super) fn list_targets(&self) -> Vec<String> {
        let answers = self.answer.iter();
        match self.from {
            LinkBase::WholeLockfile => Vec::new(),
            LinkBase::HoistedChoice => answers.cloned().collect(),
            LinkBase::Importer(_)
            | LinkBase::Snapshot(_)
            | LinkBase::Hoisted => answers
                .flat_map(|answer| answer.split(' '))
                .filter_map(Self::read_declared)
                .collect(),
        }
    }

    /// Reads the key of the instance that one declared link, such as `a=1.0.0`,
    /// leads to. The version of a package linked under another name is its key.
    /// An instance's key can hold the `=` of a patch, after its parenthesis.
    fn read_declared(declared: &str) -> Option<String> {
        let (name, version) = declared
            .split_once('=')
            .filter(|(name, _)| !name.contains('('))?;
        let is_key = PackageResolution::from_lock_key(version).is_some();
        Some(if is_key {
            version.to_owned()
        } else {
            format!("{name}@{version}")
        })
    }
}

#[cfg(test)]
mod link_read_tests;
