//! The action a level of steps runs, as the runner names it.

use std::path::{Path, PathBuf};
use turboshard_config::StepId;

use crate::check::recipe::ActionTarget;
use serde_json::{Value, json};

/// The action a level runs, as `github.action*` and `GITHUB_ACTION*` say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ActionInfo {
    /// `github.action`: the step's id, else a name made from the action's.
    name: String,
    /// Where its files are.
    path: PathBuf,
    /// `owner/repo` and the ref of a remote action.
    origin: Option<(String, String)>,
}

impl ActionInfo {
    /// The action a step with this id uses, found at `path`.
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

    /// Where the action's files are.
    pub(crate) fn action_path(&self) -> &Path {
        &self.path
    }

    /// The `github` context with this action's members set.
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

    /// The `GITHUB_ACTION*` variables a step of this action starts with.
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
