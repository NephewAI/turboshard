//! The action a level of steps runs, as the runner names it.

use std::path::{Path, PathBuf};

use crate::actions::setups::expr::{build_object, show_text};
use crate::actions::setups::spec::{StepId, Target};
use crate::environment::{VarName, VarValue};
use serde_json::Value;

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
    pub(crate) fn of(
        id: Option<&StepId>,
        target: &Target,
        path: PathBuf,
    ) -> Self {
        let (made, origin) = match target {
            Target::Local(_) => ("__self".to_owned(), None),
            Target::Remote {
                owner,
                repo,
                path,
                at,
            } => {
                let inside = path.as_ref().map(|dir| {
                    format!("_{}", dir.to_string().replace('/', "_"))
                });
                let made =
                    format!("__{owner}_{repo}{}", inside.unwrap_or_default());
                (made, Some((format!("{owner}/{repo}"), at.to_string())))
            }
        };
        Self {
            name: id.map_or(made, ToString::to_string),
            path,
            origin,
        }
    }

    /// Where the action's files are.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// The `github` context with this action's members set.
    pub(crate) fn github(&self, base: &Value) -> Value {
        let (repository, git_ref) = match &self.origin {
            Some((repository, git_ref)) => {
                (show_text(repository), show_text(git_ref))
            }
            None => (Value::Null, Value::Null),
        };
        let own = [
            ("action", show_text(&self.name)),
            ("action_path", show_text(&self.path.display())),
            ("action_repository", repository),
            ("action_ref", git_ref),
        ];
        let kept = base.as_object().into_iter().flatten();
        build_object(
            kept.map(|(key, value)| (key.clone(), value.clone()))
                .chain(own.map(|(key, value)| (key.to_owned(), value))),
        )
    }

    /// The `GITHUB_ACTION*` variables a step of this action starts with.
    pub(crate) fn variables(&self) -> Vec<(VarName, VarValue)> {
        let set = |name: &str, value: &str| {
            (VarName::from(name), VarValue::from(value))
        };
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
