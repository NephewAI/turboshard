//! The `github` and `env` contexts and a process's env.

use super::{Contexts, ProcessEnv};
use crate::actions::setups::expr::{build_object, show_or_null, show_text};
use crate::actions::setups::scope::Effects;
use crate::environment::{RunContext, VarName, VarValue};
use serde_json::Value;

/// Who the run is and which run it is.
struct Identity<'a>(&'a RunContext);

/// What started the run.
struct Trigger<'a> {
    /// The run's refs and event name.
    run: &'a RunContext,
    /// The event payload.
    event: &'a Value,
}

impl Identity<'_> {
    /// The `github` members that say who and which.
    fn members(&self) -> [(&'static str, Value); 9] {
        let run = self.0;
        [
            ("actor", show_or_null(run.actor.as_ref())),
            ("job", show_or_null(run.job.as_ref())),
            ("repository", show_or_null(run.repository.as_ref())),
            (
                "repository_owner",
                show_or_null(run.repository_owner.as_ref()),
            ),
            (
                "run_attempt",
                show_or_null(run.run_attempt.map(|n| n.0).as_ref()),
            ),
            ("run_id", show_or_null(run.run_id.map(|n| n.0).as_ref())),
            (
                "run_number",
                show_or_null(run.run_number.map(|n| n.0).as_ref()),
            ),
            (
                "triggering_actor",
                show_or_null(run.triggering_actor.as_ref()),
            ),
            ("workflow", show_or_null(run.workflow.as_ref())),
        ]
    }
}

impl Trigger<'_> {
    /// The `github` members that say what started the run.
    fn members(&self) -> [(&'static str, Value); 9] {
        let run = self.run;
        let path = run.event_path.as_ref().map(|p| p.display().to_string());
        [
            ("base_ref", show_or_null(run.base_ref.as_ref())),
            ("event", self.event.clone()),
            ("event_name", show_or_null(run.event_name.as_ref())),
            ("event_path", show_or_null(path.as_ref())),
            ("head_ref", show_or_null(run.head_ref.as_ref())),
            ("ref", show_or_null(run.git_ref.as_ref())),
            ("ref_name", show_or_null(run.ref_name.as_ref())),
            ("sha", show_or_null(run.sha.as_ref())),
            ("workflow_ref", show_or_null(run.workflow_ref.as_ref())),
        ]
    }
}

impl Contexts {
    /// The `github` context.
    pub(in super::super) fn github_value(&self) -> Value {
        let run = &self.run;
        let token = self.token.as_ref().map(|t| t.as_ref().to_owned());
        let workspace = run.workspace.as_ref().map(|p| p.display().to_string());
        let own = [
            ("action", Value::Null),
            ("action_path", Value::Null),
            ("action_ref", Value::Null),
            ("action_repository", Value::Null),
            ("api_url", show_or_null(run.api_url.as_ref())),
            ("server_url", show_or_null(run.server_url.as_ref())),
            ("token", show_or_null(token.as_ref())),
            ("workspace", show_or_null(workspace.as_ref())),
        ];
        let trigger = Trigger {
            run,
            event: &self.event,
        };
        build_object(
            own.into_iter()
                .chain(Identity(run).members())
                .chain(trigger.members()),
        )
    }

    /// The `env` context: the run's variables, then what setups exported.
    pub(in super::super) fn env_value(&self, effects: &Effects) -> Value {
        let base = self
            .env
            .0
            .iter()
            .map(|(k, v)| (k.to_string(), show_text(v)));
        let added = effects
            .env
            .iter()
            .map(|(k, v)| (k.to_string(), show_text(v)));
        build_object(base.chain(added))
    }

    /// A process's env before a step adds its own: the run's, then the setups'.
    pub(in super::super) fn process_env(
        &self,
        effects: &Effects,
    ) -> ProcessEnv {
        let mut env = self.env.0.clone();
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
