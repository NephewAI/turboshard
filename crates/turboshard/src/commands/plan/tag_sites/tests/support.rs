//! A refused tag, and the turbo.json files that write it.

use std::fs;
use std::path::Path;

use bolero_generator::TypeGenerator;
use std::collections::BTreeMap;
use turboshard_plan::{
    CapName, EnvVar, OverlayName, PackageName, PlanError, PoolName, TaskKey,
    TaskName,
};

use crate::commands::plan::PlanCommandError;
use crate::commands::plan::command_error::RefusedTagError;
use crate::diagnostic_report::DiagnosticReport;
use turboshard_setups::protocol::{SourceColumn, SourceLine};

/// Which kind of tag the planner refuses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum TagKind {
    /// `needs:`.
    Needs,
    /// `pool:`.
    Pool,
    /// `env:`.
    Env,
}

/// Where the task's tag is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
pub(super) enum TagHome {
    /// In the package's own turbo.json.
    Own,
    /// In the root's, which the package's extends.
    Root,
}

/// Text that holds the tag's literal but doesn't write the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TagDecoy {
    /// Nothing.
    None,
    /// A line comment.
    Line,
    /// A block comment over three lines.
    Block,
    /// A description holding the literal.
    Description,
    /// Another task's tags holding the literal.
    OtherTask,
}

/// Which task's tags hold the tag.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum PlacedTag {
    /// The refused task's own.
    Task,
    /// Another task's, the one place the literal is.
    Elsewhere,
}

/// The file's extension.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum TagExtension {
    /// `turbo.json`.
    Json,
    /// `turbo.jsonc`.
    Jsonc,
}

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
    decoy: TagDecoy,
    /// Which task's tags hold it.
    placed: PlacedTag,
    /// The extension.
    extension: TagExtension,
}

/// Where the layout put the tag, and where a report says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TagPlace {
    /// The path from the checkout.
    pub(super) file: String,
    /// The line.
    pub(super) line: SourceLine,
    /// The column.
    pub(super) column: SourceColumn,
}

impl TagPlace {
    /// Where the problem's report puts its tag, if it puts it anywhere.
    pub(super) fn of_problem(problem: &RefusedTagError) -> Option<Self> {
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

    /// The file and line, as a report's snippet header starts.
    pub(super) fn to_header(&self) -> String {
        format!("{}:{}:", self.file, self.line)
    }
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
    const DIR: &'static str = "packages/p";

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
    fn literal_text(&self) -> String {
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

    /// Writes the site's files under `root`, and says where the tag is.
    pub(super) fn write_site(&self, root: &Path) -> std::io::Result<TagPlace> {
        let name = match self.extension {
            TagExtension::Json => "turbo.json",
            TagExtension::Jsonc => "turbo.jsonc",
        };
        let own = format!("{}/{name}", Self::DIR);
        let (tagged, line, column) = self.collect_tagged_lines();
        let (files, file) = match self.home {
            TagHome::Own => (vec![(own.clone(), tagged)], own),
            TagHome::Root => (
                vec![(own, self.collect_untagged_lines()), (name.into(), tagged)],
                name.to_owned(),
            ),
        };
        files.into_iter().try_for_each(|(path, lines)| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap_or(root))?;
            fs::write(path, lines.join("\n"))
        })?;
        Ok(TagPlace {
            file,
            line: SourceLine(line),
            column: SourceColumn(column),
        })
    }

    /// Lines at the top level that hold the literal without tagging.
    fn top_decoy(&self) -> Vec<String> {
        let literal = self.literal_text();
        match self.decoy {
            TagDecoy::Line => vec![format!("  // {literal}")],
            TagDecoy::Block => {
                vec!["  /*".into(), format!("  {literal}"), "*/".into()]
            }
            TagDecoy::Description => {
                vec![format!("  \"description\": {literal},")]
            }
            TagDecoy::None | TagDecoy::OtherTask => Vec::new(),
        }
    }

    /// Lines among the tasks that hold the literal in another task's tags.
    fn task_decoy(&self) -> Vec<String> {
        match (self.decoy, self.placed) {
            (TagDecoy::OtherTask, PlacedTag::Task) => vec![format!(
                "    \"test\": {{\"tags\": [{}]}},",
                self.literal_text()
            )],
            _ => Vec::new(),
        }
    }

    /// The package's lines, which extend the root and tag nothing.
    fn collect_untagged_lines(&self) -> Vec<String> {
        let top = ["{".to_owned(), "  \"extends\": [\"//\"],".into()];
        let tasks = ["  \"tasks\": {".to_owned()];
        let build = ["    \"build\": {\"outputs\": []}".to_owned()];
        let end = ["  }".to_owned(), "}".into()];
        top.into_iter()
            .chain(self.top_decoy())
            .chain(tasks)
            .chain(self.task_decoy())
            .chain(build)
            .chain(end)
            .collect()
    }

    /// The lines that write the tag, and the tag's line and column.
    fn collect_tagged_lines(&self) -> (Vec<String>, u32, u32) {
        let task = match self.placed {
            PlacedTag::Task => "build",
            PlacedTag::Elsewhere => "test",
        };
        let before = ["{".to_owned()]
            .into_iter()
            .chain(self.top_decoy())
            .chain(["  \"tasks\": {".to_owned()])
            .chain(self.task_decoy())
            .chain([format!("    \"{task}\": {{")])
            .collect::<Vec<_>>();
        let key = "      \"tags\": [\"$TURBO_EXTENDS$\", ";
        let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
        let line = count(before.len()).saturating_add(1);
        let column = count(key.len()).saturating_add(1);
        let lines = before
            .into_iter()
            .chain([
                format!("{key}{}]", self.literal_text()),
                "    }".into(),
                "  }".into(),
                "}".into(),
            ])
            .collect();
        (lines, line, column)
    }
}
