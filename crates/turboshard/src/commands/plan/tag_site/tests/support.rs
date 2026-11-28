//! A refused tag, and what the planner says about it.

use bolero_generator::TypeGenerator;
use turboshard_plan::{
    CapName, CommaList, EnvVar, OverlayName, PackageName, PlanError, PoolName,
    TaskKey, TaskName,
};

use super::kinds::{Decoy, Ending, Extension, Home, Kind, Lead, Placed};
use crate::commands::plan::PlanFailure;
use crate::commands::plan::error::TagProblem;
use crate::turbo::graph::{PackageDir, PackageDirs};
mod files;
pub(super) use files::{char_at, write_site};

/// A refused tag, and the turbo.json files that write it.
#[derive(Debug, Clone, TypeGenerator)]
pub(super) struct Site {
    /// The kind of tag.
    pub(super) kind: Kind,
    /// The name in the tag.
    pub(super) name: CapName,
    /// Where it is written.
    pub(super) home: Home,
    /// What else holds the literal.
    pub(super) decoy: Decoy,
    /// What comes before the tag.
    pub(super) lead: Lead,
    /// Which task's tags hold it.
    pub(super) placed: Placed,
    /// How lines end.
    pub(super) ending: Ending,
    /// The extension.
    pub(super) extension: Extension,
    /// The spaces of one indent.
    #[generator(0usize..=3)]
    pub(super) indent: usize,
}

/// The problem a failure holds, when it is a tag's.
pub(super) fn problem(failure: PlanFailure) -> Option<TagProblem> {
    match failure {
        PlanFailure::Tagged(problem) => Some(problem),
        _ => None,
    }
}

impl Site {
    /// The package's directory.
    pub(super) const DIR: &'static str = "packages/p";

    /// The package's name.
    pub(super) fn package() -> PackageName {
        PackageName::from("p")
    }

    /// The refused task.
    pub(super) fn task() -> TaskKey {
        TaskKey {
            package: Self::package(),
            task: TaskName::from("build"),
        }
    }

    /// The directories of the root and the package.
    pub(super) fn dirs() -> PackageDirs {
        [
            (PackageName::from("//"), PackageDir::from("")),
            (Self::package(), PackageDir::from(Self::DIR)),
        ]
        .into_iter()
        .collect()
    }

    /// The tag as turbo.json writes it, with its quotes.
    pub(super) fn literal(&self) -> String {
        let prefix = match self.kind {
            Kind::Needs => "needs",
            Kind::Pool => "pool",
            Kind::Env => "env",
        };
        format!("\"{prefix}:{}\"", self.name)
    }

    /// The error the planner raises for the tag, knowing nothing else.
    pub(super) fn error(&self) -> PlanError {
        let (name, task) = (self.name.0.as_str(), Self::task());
        match self.kind {
            Kind::Needs => PlanError::UnknownCapability {
                name: CapName::from(name),
                task,
                known: CommaList(Vec::new()),
            },
            Kind::Pool => PlanError::UnknownPool {
                name: PoolName::from(name),
                task,
                pools: CommaList(Vec::new()),
            },
            Kind::Env => PlanError::UnknownOverlay {
                name: OverlayName::from(name),
                task,
            },
        }
    }

    /// An error that refuses no tag.
    pub(super) fn untagged(&self) -> PlanError {
        PlanError::OverlayOutsidePassThrough {
            overlay: OverlayName::from(self.name.0.as_str()),
            variable: EnvVar::from("A"),
            task: Self::task(),
        }
    }
}
