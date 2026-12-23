//! A link a task looked for, and where it looked.

use bolero_generator::TypeGenerator;
use serde::{Deserialize, Serialize};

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
    /// The name it looked for, `*` for all, or `@scope/*` for a scope.
    pub name: String,
    /// The lockfile's answer, or `None` when nothing is declared there.
    pub answer: Option<String>,
}

impl LinkRead {
    /// A look at the hoisted link `name` that leads to the workspace's package
    /// in `directory`.
    pub(super) fn from_package(name: &str, directory: &str) -> Self {
        Self {
            from: LinkBase::HoistedChoice,
            name: name.to_owned(),
            answer: Some(format!("{LINKED}{directory}")),
        }
    }
}
