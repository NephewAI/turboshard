//! This module holds how the runner names the action that a level of steps
//! runs.

use std::path::{Path, PathBuf};
use turboshard_config::StepId;

use crate::check::recipe::ActionTarget;
use serde_json::{Value, json};

/// The action that a level runs, as the `github.action*` context members and
/// the `GITHUB_ACTION*` variables describe it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActionInfo {
    /// The `github.action` value, which is the step's id or else a name made
    /// from the action's location.
    name: String,
    /// The directory that holds the action's files.
    path: PathBuf,
    /// The `owner/repo` and the ref of a remote action, or `None` for a local
    /// action.
    origin: Option<(String, String)>,
}

impl ActionInfo {
    /// Creates the info of the action that a step with this id uses, found at
    /// `path`.
    pub(crate) fn from_uses(
        id: Option<&StepId>,
        target: &ActionTarget,
        path: PathBuf,
    ) -> Self {
        let (made, origin) = match target {
            ActionTarget::Local(_) => ("__self".to_owned(), None),
            ActionTarget::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let inside = path
                    .as_ref()
                    .map(|dir| format!("_{}", dir.replace('/', "_")));
                let made =
                    format!("__{owner}_{repo}{}", inside.unwrap_or_default());
                (made, Some((format!("{owner}/{repo}"), at.clone())))
            }
        };
        Self {
            name: id.map_or(made, ToString::to_string),
            path,
            origin,
        }
    }

    /// Returns the directory that holds the action's files.
    pub(crate) fn action_path(&self) -> &Path {
        &self.path
    }

    /// Returns the `github` context with this action's members set.
    pub(crate) fn github_context(&self, base: &Value) -> Value {
        let (repository, git_ref) = (self.origin.as_ref())
            .map_or((None, None), |(repository, git_ref)| {
                (Some(repository), Some(git_ref))
            });
        let own = json!({
            "action": self.name,
            "action_path": self.path.display().to_string(),
            "action_repository": repository,
            "action_ref": git_ref,
        });
        let members = [base, &own].into_iter().filter_map(Value::as_object);
        Value::Object(
            members
                .flatten()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect(),
        )
    }

    /// Returns the `GITHUB_ACTION*` variables that a step of this action starts
    /// with.
    pub(crate) fn env_variables(&self) -> Vec<(String, String)> {
        let set =
            |name: &str, value: &str| (String::from(name), String::from(value));
        let mut env = vec![
            set("GITHUB_ACTION", &self.name),
            set("GITHUB_ACTION_PATH", &self.path.display().to_string()),
        ];
        if let Some((repository, git_ref)) = &self.origin {
            env.push(set("GITHUB_ACTION_REPOSITORY", repository));
            env.push(set("GITHUB_ACTION_REF", git_ref));
        }
        env
    }
}
