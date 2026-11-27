//! The `github` and `env` contexts and a process's env.

use std::path::Path;

use super::{Contexts, ProcessEnv};
use crate::actions::setups::expr::Value;
use crate::actions::setups::scope::Effects;
use crate::environment::{VarName, VarValue};

impl Contexts {
    /// The `github` context.
    pub(in super::super) fn github_value(&self) -> Value {
        let run = &self.run;
        Value::object([
            ("action_path", Value::Null),
            ("api_url", Value::shown(run.api_url.as_ref())),
            ("event", self.event.clone()),
            ("event_name", Value::shown(run.event_name.as_ref())),
            (
                "event_path",
                Value::shown(
                    run.event_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .as_ref(),
                ),
            ),
            ("head_ref", Value::shown(run.head_ref.as_ref())),
            ("ref", Value::shown(run.git_ref.as_ref())),
            ("ref_name", Value::shown(run.ref_name.as_ref())),
            ("repository", Value::shown(run.repository.as_ref())),
            (
                "run_attempt",
                Value::shown(run.run_attempt.map(|n| n.0).as_ref()),
            ),
            ("run_id", Value::shown(run.run_id.map(|n| n.0).as_ref())),
            ("server_url", Value::shown(run.server_url.as_ref())),
            ("sha", Value::shown(run.sha.as_ref())),
            ("workflow_ref", Value::shown(run.workflow_ref.as_ref())),
            ("workspace", Value::text(&self.workspace.display())),
        ])
    }

    /// The `env` context: the run's variables, then what setups exported.
    pub(in super::super) fn env_value(&self, effects: &Effects) -> Value {
        let base = self
            .env
            .0
            .iter()
            .map(|(k, v)| (k.to_string(), Value::text(v)));
        let added = effects
            .env
            .iter()
            .map(|(k, v)| (k.to_string(), Value::text(v)));
        Value::object(base.chain(added))
    }

    /// A process's env before a step adds its own: the run's, then the setups'.
    pub(in super::super) fn process_env(
        &self,
        effects: &Effects,
    ) -> ProcessEnv {
        let mut env = self.env.0.clone();
        let shown = |path: &Path| VarValue::from(path.display().to_string());
        env.entry(VarName::from("GITHUB_WORKSPACE"))
            .or_insert_with(|| shown(&self.workspace));
        env.entry(VarName::from("RUNNER_TEMP"))
            .or_insert_with(|| shown(&self.temp));
        env.extend(effects.env.iter().map(|(k, v)| {
            (VarName::from(k.to_string()), VarValue::from(v.to_string()))
        }));
        if !effects.path.is_empty() {
            let path = VarName::from("PATH");
            let dirs =
                effects.path.iter().rev().map(|d| d.display().to_string());
            let old = env.get(&path).map(ToString::to_string);
            let joined = dirs.chain(old).collect::<Vec<_>>().join(":");
            env.insert(path, VarValue::from(joined));
        }
        env
    }
}
