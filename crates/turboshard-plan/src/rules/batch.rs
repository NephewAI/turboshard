//! The config's `batch` section: which tasks run as one tool invocation per
//! shard, and how that invocation's output splits back per task.

mod size;
mod text;

use std::collections::BTreeMap;

use bolero_generator::{TypeGenerator, produce};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::names::TaskName;

pub use size::{BatchSizeError, MaxBatchMembers};
pub use text::{BatchCommand, BatchScript, BatchTail, BatchTextError};

/// # Batch Output Format
///
/// How a batch's machine-readable output splits back per member.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum BatchFormat {
    /// Checkstyle XML: each `file` element's `name` says the member it
    /// belongs to, by the member's package directory.
    Checkstyle,
}

/// # Batch Failure Level
///
/// The least serious report entry that fails the member it belongs to. It
/// should match the tool's own exit: a tool that exits 1 on warnings needs
/// `warning`.
///
/// # Examples
///
/// ```
/// use turboshard_plan::BatchFailOn;
///
/// assert_eq!(BatchFailOn::default(), BatchFailOn::Error);
/// let level: BatchFailOn = serde_json::from_str(r#""warning""#).unwrap();
/// assert_eq!(level, BatchFailOn::Warning);
/// ```
#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(rename_all = "kebab-case")]
pub enum BatchFailOn {
    /// Only an error entry fails a member.
    #[default]
    Error,
    /// A warning entry fails a member too, as the tool's own exit does with
    /// warnings denied.
    Warning,
}

/// # Batch Definition
///
/// How the ready tasks of one task name run as a batch in a shard: the
/// members, the command that runs once for all of them, the format that splits
/// its output and what each member still runs alone.
///
/// # Examples
///
/// ```
/// use turboshard_plan::BatchDefinition;
///
/// let batch: BatchDefinition = serde_json::from_str(
///     r#"{"run": "lint {dirs}", "format": "checkstyle", "max-members": 8}"#,
/// ).unwrap();
/// assert_eq!(u16::from(batch.max_members), 8);
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct BatchDefinition {
    /// The exact package script text that makes a task a member;
    /// `None` makes every package's task of this name a member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub script: Option<BatchScript>,
    /// The command that runs once from the repository root for a whole batch,
    /// with `{dirs}` standing for the members' package directories.
    pub run: BatchCommand,
    /// The report format of the command's output.
    pub format: BatchFormat,
    /// The least serious entry that fails a member; `error` when left out.
    #[serde(default)]
    pub fail_on: BatchFailOn,
    /// The command each member runs alone in its package directory when the
    /// batch found nothing in it; `None` means it runs nothing more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tail: Option<BatchTail>,
    /// The most members in one batch; 16 when left out.
    #[serde(default)]
    pub max_members: MaxBatchMembers,
}

/// # Batch Rules
///
/// The config's `batch` section: the batch definition of each task name. A
/// task name with no entry never runs in a batch.
///
/// # Examples
///
/// ```
/// use turboshard_plan::{BatchRules, TaskName};
///
/// let rules: BatchRules = serde_json::from_str(
///     r#"{"lint": {"run": "lint {dirs}", "format": "checkstyle"}}"#,
/// ).unwrap();
/// assert!(rules.find_definition(&TaskName::from("lint")).is_some());
/// assert!(rules.find_definition(&TaskName::from("test")).is_none());
/// ```
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(transparent)]
pub struct BatchRules(
    #[generator(produce::<BTreeMap<_, _>>().with().len(0usize..=2))]
    pub(crate) BTreeMap<TaskName, BatchDefinition>,
);

impl BatchRules {
    /// # Find Batch Definition
    ///
    /// Returns the definition for tasks named `task`, if the config has one.
    #[must_use]
    pub fn find_definition(&self, task: &TaskName) -> Option<&BatchDefinition> {
        self.0.get(task)
    }
}

#[cfg(test)]
mod batch_tests;
