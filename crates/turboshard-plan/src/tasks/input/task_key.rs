//! The [`TaskKey`] type: a task's identity as its package and its name.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde_with::{DeserializeFromStr, SerializeDisplay};
use turborepo_task_id::TaskId;

use crate::names::{InputText, PackageName, TaskName};

/// # Turbo Task Identifier
///
/// A task's identity, which is its package and its name written as
/// `package#task`.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskKey;
/// use turborepo_task_id::TaskId;
///
/// let key: TaskKey = "@nephew/app#test:web".parse().unwrap();
/// assert_eq!(key.package.0, "@nephew/app");
/// assert_eq!(TaskId::from(&key).to_string(), "@nephew/app#test:web");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    JsonSchema,
    TypeGenerator,
    SerializeDisplay,
    DeserializeFromStr,
)]
#[schemars(with = "String")]
pub struct TaskKey {
    /// The workspace package, or `//` for the root.
    pub package: PackageName,
    /// The task's name inside that package.
    pub task: TaskName,
}

/// # Invalid Task Identifier Error
///
/// The error for a task id that has no `#` between its package and its name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "task id `{0}` has no `package#task` shape; \
     write the package, then `#`, then the task"
)]
pub struct TaskKeyError(pub InputText);

impl From<&TaskKey> for TaskId<'static> {
    fn from(key: &TaskKey) -> Self {
        Self::from_static(key.package.0.clone(), key.task.0.clone())
    }
}

impl From<&TaskId<'_>> for TaskKey {
    fn from(id: &TaskId<'_>) -> Self {
        Self {
            package: PackageName::from(id.package()),
            task: TaskName::from(id.task()),
        }
    }
}

impl FromStr for TaskKey {
    type Err = TaskKeyError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.split_once('#') {
            Some((package, task)) if !package.is_empty() => Ok(Self {
                package: package.into(),
                task: task.into(),
            }),
            _ => Err(TaskKeyError(InputText::from(raw))),
        }
    }
}

impl fmt::Display for TaskKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.package, self.task)
    }
}
