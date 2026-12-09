//! The tags that a `turbo.json` file writes for its tasks, read with turbo's
//! own parser so that each tag carries the place it is written.

use miette::SourceSpan;
use turborepo_turbo_json::{Pipeline, RawPackageTurboJson, RawRootTurboJson};

/// The name that turbo's parser reports for a file whose name it is not given.
const FILE_NAME: &str = "turbo.json";

/// # Turbo JSON Scope
///
/// The kind of `turbo.json` file, which decides how turbo reads it: the file at
/// the repository root or the file of a package.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurboJsonScope {
    /// The `turbo.json` at the repository root.
    Root,
    /// The `turbo.json` in a package's directory.
    Package,
}

impl TurboJsonScope {
    /// # Scope of a Directory
    ///
    /// Returns the scope of the `turbo.json` in a directory given relative to
    /// the repository root: the root for an empty path, a package otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::TurboJsonScope;
    ///
    /// assert_eq!(TurboJsonScope::from_directory(""), TurboJsonScope::Root);
    /// let scope = TurboJsonScope::from_directory("packages/web");
    /// assert_eq!(scope, TurboJsonScope::Package);
    /// ```
    #[must_use]
    pub const fn from_directory(directory: &str) -> Self {
        if directory.is_empty() {
            Self::Root
        } else {
            Self::Package
        }
    }
}

/// # Task Tag Literal
///
/// One string in the `tags` of a task in a `turbo.json` file, with the place
/// where it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskTagLiteral {
    /// The task's name as the file's `tasks` key writes it, such as `build` or
    /// `web#build`.
    pub task: String,
    /// The tag with its JSON escapes resolved and without its quotes.
    pub tag: String,
    /// The span of the quoted string in the file's text, in bytes.
    pub at: SourceSpan,
}

impl TaskTagLiteral {
    /// # List Tags of Every Task
    ///
    /// Lists the tag strings of every task in the text of a `turbo.json`, in
    /// task order, as turbo reads them. Text that turbo cannot parse gives an
    /// empty list.
    ///
    /// # Examples
    ///
    /// ```
    /// use turboshard_turbo::{TaskTagLiteral, TurboJsonScope};
    ///
    /// let text = r#"{ "tasks": { "build": { "tags": ["pool:big"] } } }"#;
    /// let tags = TaskTagLiteral::list_in_tasks(text, TurboJsonScope::Root);
    /// assert_eq!(tags[0].task, "build");
    /// assert_eq!(tags[0].tag, "pool:big");
    /// assert_eq!((tags[0].at.offset(), tags[0].at.len()), (33, 10));
    /// ```
    #[must_use]
    pub fn list_in_tasks(text: &str, scope: TurboJsonScope) -> Vec<Self> {
        let tasks = match scope {
            TurboJsonScope::Root => RawRootTurboJson::parse(text, FILE_NAME)
                .ok()
                .and_then(|file| file.tasks),
            TurboJsonScope::Package => {
                RawPackageTurboJson::parse(text, FILE_NAME)
                    .ok()
                    .and_then(|file| file.tasks)
            }
        };
        tasks
            .into_iter()
            .flat_map(|Pipeline(tasks)| tasks)
            .flat_map(|(name, definition)| {
                let task = name.to_string();
                definition.value.tags.into_iter().flatten().filter_map(
                    move |tag| {
                        Some(Self {
                            task: task.clone(),
                            at: tag.range.clone()?.into(),
                            tag: tag.value.to_string(),
                        })
                    },
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tag_literal_tests;
