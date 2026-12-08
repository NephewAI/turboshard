//! Shared test code that builds a refused tag and the planner error about it.

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;
use turboshard_plan::{
    CapName, EnvVar, OverlayName, PackageName, PlanError, PoolName, TaskKey,
    TaskName,
};

use crate::commands::plan::tag_sites::RefusedTagError;

mod kinds;
mod layout;
mod place;

use self::kinds::{PlacedTag, TagDecoy, TagExtension};
pub(super) use self::kinds::{TagHome, TagKind};
pub(super) use self::place::TagPlace;

/// A refused tag, and the `turbo.json` files that write it.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct TagSite {
    /// The kind of tag.
    pub(super) kind: TagKind,
    /// The name inside the tag.
    pub(super) name: CapName,
    /// Where the tag is written.
    pub(super) home: TagHome,
    /// What else holds the literal without tagging.
    decoy: TagDecoy,
    /// Which task's tags hold the tag.
    placed: PlacedTag,
    /// The file extension.
    extension: TagExtension,
}

/// Gives the problem that a failure holds, when it is about a tag.
pub(super) fn find_tag_problem(
    failure: Result<RefusedTagError, PlanError>,
) -> Option<RefusedTagError> {
    failure.ok()
}

impl TagSite {
    /// The directory of the package.
    const DIR: &'static str = "packages/p";

    /// The name of the package.
    pub(super) fn package_name() -> PackageName {
        PackageName::from("p")
    }

    /// Builds the refused task.
    pub(super) fn task_key() -> TaskKey {
        TaskKey {
            package: Self::package_name(),
            task: TaskName::from("build"),
        }
    }

    /// Gives the directories of the root and the package.
    pub(super) fn package_dirs() -> BTreeMap<PackageName, String> {
        [
            (PackageName::from("//"), String::new()),
            (Self::package_name(), String::from(Self::DIR)),
        ]
        .into_iter()
        .collect()
    }

    /// Gives the tag as `turbo.json` writes it, with its quotes.
    fn literal_text(&self) -> String {
        let prefix = match self.kind {
            TagKind::Needs => "needs",
            TagKind::Pool => "pool",
            TagKind::Env => "env",
        };
        format!("\"{prefix}:{}\"", self.name)
    }

    /// Builds the error that the planner raises for the tag when it knows
    /// nothing else.
    pub(super) fn plan_error(&self) -> PlanError {
        let (name, task) = (self.name.0.as_str(), Self::task_key());
        match self.kind {
            TagKind::Needs => PlanError::UnknownCapability {
                name: CapName::from(name),
                task,
                known: Vec::new(),
            },
            TagKind::Pool => PlanError::UnknownPool {
                name: PoolName::from(name),
                task,
                pools: Vec::new(),
            },
            TagKind::Env => PlanError::UnknownOverlay {
                name: OverlayName::from(name),
                task,
            },
        }
    }

    /// Builds an error that refuses no tag.
    pub(super) fn untagged_plan_error(&self) -> PlanError {
        PlanError::OverlayOutsidePassThrough {
            overlay: OverlayName::from(self.name.0.as_str()),
            variable: EnvVar::from("A"),
            task: Self::task_key(),
        }
    }
}
