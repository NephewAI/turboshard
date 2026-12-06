//! A refused tag, and what the planner says about it.

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;
use turboshard_plan::{
    CapName, EnvVar, OverlayName, PackageName, PlanError, PoolName, TaskKey,
    TaskName,
};

use super::kinds::{
    PlacedTag, TagDecoy, TagEnding, TagExtension, TagHome, TagKind, TagLead,
};
use crate::commands::plan::PlanCommandError;
use crate::commands::plan::command_error::RefusedTagError;
mod files;
mod place;
pub(super) use files::write_site;
pub(super) use place::TagPlace;

/// A refused tag, and the turbo.json files that write it.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct TagSite {
    /// The kind of tag.
    pub(super) kind: TagKind,
    /// The name in the tag.
    pub(super) name: CapName,
    /// Where it is written.
    pub(super) home: TagHome,
    /// What else holds the literal.
    pub(super) decoy: TagDecoy,
    /// What comes before the tag.
    pub(super) lead: TagLead,
    /// Which task's tags hold it.
    pub(super) placed: PlacedTag,
    /// How lines end.
    pub(super) ending: TagEnding,
    /// The extension.
    pub(super) extension: TagExtension,
    /// The spaces of one indent.
    #[generator(0usize..=3)]
    pub(super) indent: usize,
}

/// The problem a failure holds, when it is a tag's.
pub(super) fn find_tag_problem(
    failure: PlanCommandError,
) -> Option<RefusedTagError> {
    match failure {
        PlanCommandError::Tagged(problem) => Some(problem),
        _ => None,
    }
}

impl TagSite {
    /// The package's directory.
    pub(super) const DIR: &'static str = "packages/p";

    /// The package's name.
    pub(super) fn package_name() -> PackageName {
        PackageName::from("p")
    }

    /// The refused task.
    pub(super) fn task_key() -> TaskKey {
        TaskKey {
            package: Self::package_name(),
            task: TaskName::from("build"),
        }
    }

    /// The directories of the root and the package.
    pub(super) fn package_dirs() -> BTreeMap<PackageName, String> {
        [
            (PackageName::from("//"), String::new()),
            (Self::package_name(), String::from(Self::DIR)),
        ]
        .into_iter()
        .collect()
    }

    /// The tag as turbo.json writes it, with its quotes.
    pub(super) fn literal_text(&self) -> String {
        let prefix = match self.kind {
            TagKind::Needs => "needs",
            TagKind::Pool => "pool",
            TagKind::Env => "env",
        };
        format!("\"{prefix}:{}\"", self.name)
    }

    /// The error the planner raises for the tag, knowing nothing else.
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

    /// An error that refuses no tag.
    pub(super) fn untagged_plan_error(&self) -> PlanError {
        PlanError::OverlayOutsidePassThrough {
            overlay: OverlayName::from(self.name.0.as_str()),
            variable: EnvVar::from("A"),
            task: Self::task_key(),
        }
    }
}
