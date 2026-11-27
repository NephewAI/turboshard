//! A task's identity: its package and its name.

use std::fmt;
use std::str::FromStr;

use bolero_generator::TypeGenerator;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use turborepo_task_id::TaskId;

use crate::names::{InputText, PackageName, TaskName};

/// A task's identity: its package and its name, as `package#task`.
///
/// # Examples
///
/// ```
/// use turboshard_plan::TaskKey;
///
/// let key: TaskKey = "@nephew/app#test:web".parse().unwrap();
/// assert_eq!(key.package.0, "@nephew/app");
/// assert_eq!(key.to_task_id().to_string(), "@nephew/app#test:web");
/// ```
#[derive(
    Debug,
    Clone,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    TypeGenerator,
)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct TaskKey {
    /// The workspace package, `//` for the root.
    pub package: PackageName,
    /// The task's name in that package.
    pub task: TaskName,
}

/// A task id with no `#` between its package and its name.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "task id `{0}` has no `package#task` shape; \
     write the package, then `#`, then the task"
)]
pub struct TaskKeyError(pub InputText);

impl TaskKey {
    /// The same id as turbo's type.
    #[must_use]
    pub fn to_task_id(&self) -> TaskId<'static> {
        TaskId::from_static(self.package.0.clone(), self.task.0.clone())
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

impl TryFrom<String> for TaskKey {
    type Error = TaskKeyError;

    fn try_from(raw: String) -> Result<Self, Self::Error> {
        raw.parse()
    }
}

impl fmt::Display for TaskKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}", self.package, self.task)
    }
}

impl From<TaskKey> for String {
    fn from(key: TaskKey) -> Self {
        key.to_string()
    }
}
