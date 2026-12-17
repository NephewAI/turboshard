//! Shared test code that builds a refused tag and the planner error about it.

mod layout;

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;
use turboshard_plan::{
    BeforeTagError, CapName, EnvVar, OverlayName, PackageName, PlanError,
    PoolName, TaskKey, TaskName,
};
use turboshard_setups::protocol::{SourceColumn, SourceLine};

use crate::commands::plan::tag_sites::RefusedTagError;
use crate::diagnostic_report::DiagnosticReport;

/// The kind of tag that the planner refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TagKind {
    /// A `needs:` tag.
    Needs,
    /// A `pool:` tag.
    Pool,
    /// An `env:` tag.
    Env,
    /// A `before:` tag.
    Before,
}

/// Where the task's tag is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(crate) enum TagHome {
    /// In the package's own `turbo.json`.
    Own,
    /// In the root's `turbo.json`, which the package's file extends.
    Root,
}

/// Text that holds the tag's literal but does not write the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum TagDecoy {
    /// No such text.
    None,
    /// A line comment.
    Line,
    /// A block comment over three lines.
    Block,
    /// A description that holds the literal.
    Description,
    /// The tags of another task that hold the literal.
    OtherTask,
}

/// The task whose tags hold the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum PlacedTag {
    /// The tags of the refused task itself.
    Task,
    /// The tags of another task, which is the only place the literal appears.
    Elsewhere,
}

/// The extension of the file.
#[derive(Debug, Clone, Copy, TypeGenerator)]
pub(crate) enum TagExtension {
    /// The file is `turbo.json`.
    Json,
    /// The file is `turbo.jsonc`.
    Jsonc,
}

/// Where the layout put the tag, and where a report says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TagPlace {
    /// The path of the file, relative to the checkout.
    pub(crate) file: String,
    /// The line number of the tag.
    pub(crate) line: SourceLine,
    /// The column number of the tag.
    pub(crate) column: SourceColumn,
}

impl TagPlace {
    /// Gives the place where the problem's report puts its tag, if it puts it
    /// anywhere.
    pub(crate) fn of_problem(problem: &RefusedTagError) -> Option<Self> {
        let first = DiagnosticReport(problem)
            .to_annotations()
            .into_iter()
            .next()?;
        Some(Self {
            file: first.file?,
            line: first.line?,
            column: first.col?,
        })
    }

    /// Gives the file and line, as a report's snippet header starts.
    pub(crate) fn to_header(&self) -> String {
        format!("{}:{}:", self.file, self.line)
    }
}

/// A refused tag, and the `turbo.json` files that write it.
#[derive(Debug, Clone, TypeGenerator)]
pub(crate) struct TagSite {
    /// The kind of tag.
    pub(crate) kind: TagKind,
    /// The name inside the tag.
    pub(crate) name: CapName,
    /// Where the tag is written.
    pub(crate) home: TagHome,
    /// What else holds the literal without tagging.
    decoy: TagDecoy,
    /// Which task's tags hold the tag.
    placed: PlacedTag,
    /// The file extension.
    extension: TagExtension,
}

/// Gives the problem that a failure holds, when it is about a tag.
pub(crate) fn find_tag_problem(
    failure: Result<RefusedTagError, PlanError>,
) -> Option<RefusedTagError> {
    failure.ok()
}

impl TagSite {
    /// The directory of the package.
    const DIR: &'static str = "packages/p";

    /// The name of the package.
    pub(crate) fn package_name() -> PackageName {
        PackageName::from("p")
    }

    /// Builds the refused task.
    pub(crate) fn task_key() -> TaskKey {
        TaskKey {
            package: Self::package_name(),
            task: TaskName::from("build"),
        }
    }

    /// Gives the directories of the root and the package.
    pub(crate) fn package_dirs() -> BTreeMap<PackageName, String> {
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
            TagKind::Before => "before",
        };
        format!("\"{prefix}:{}\"", self.name)
    }

    /// Builds the error that the planner raises for the tag when it knows
    /// nothing else.
    pub(crate) fn plan_error(&self) -> PlanError {
        let (name, task) = (self.name.0.as_str(), Self::task_key());
        match self.kind {
            TagKind::Needs => PlanError::UnknownCapability {
                name: CapName::from(name),
                task,
                known: Vec::new(),
            },
            TagKind::Before => PlanError::BeforeTag(BeforeTagError::Unknown {
                name: CapName::from(name),
                task,
                known: Vec::new(),
            }),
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
    pub(crate) fn untagged_plan_error(&self) -> PlanError {
        PlanError::OverlayOutsidePassThrough {
            overlay: OverlayName::from(self.name.0.as_str()),
            variable: EnvVar::from("A"),
            task: Self::task_key(),
        }
    }
}
