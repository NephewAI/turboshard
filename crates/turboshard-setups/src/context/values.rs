//! The `github` and `env` contexts and a process's env.

use super::{ProcessEnv, RunContext, SetupContexts};
use crate::scope::EnvAndPath;
use serde_json::{Value, json};
use turboshard_plan::EnvVar;

/// Who the run is and which run it is.
struct IdentityMembers<'a>(&'a RunContext);

/// What started the run, and where it left its files.
struct TriggerMembers<'a>(&'a SetupContexts);

impl IdentityMembers<'_> {
    /// The `github` members that say who and which.
    fn to_members(&self) -> Value {
        let run = self.0;
        json!({
            "actor": run.actor,
            "job": run.job,
            "repository": run.repository,
            "repository_owner": run.repository_owner,
            "run_attempt": run.run_attempt.map(|n| n.0.to_string()),
            "run_id": run.run_id.map(|n| n.0.to_string()),
            "run_number": run.run_number.map(|n| n.0.to_string()),
            "triggering_actor": run.triggering_actor,
            "workflow": run.workflow,
        })
    }
}

impl TriggerMembers<'_> {
    /// The `github` members for the trigger, the token and the action.
    fn to_members(&self) -> Value {
        let run = &self.0.run;
        let shown = |path: &Option<std::path::PathBuf>| {
            path.as_ref().map(|p| p.display().to_string())
        };
        json!({
            "action": null,
            "action_path": null,
            "action_ref": null,
            "action_repository": null,
            "api_url": run.api_url,
            "base_ref": run.base_ref,
            "event": self.0.event,
            "event_name": run.event_name,
            "event_path": shown(&run.event_path),
            "head_ref": run.head_ref,
            "ref": run.git_ref,
            "ref_name": run.ref_name,
            "server_url": run.server_url,
            "sha": run.sha,
            "token": self.0.token.as_ref().map(AsRef::<str>::as_ref),
            "workflow_ref": run.workflow_ref,
            "workspace": shown(&run.workspace),
        })
    }
}

impl SetupContexts {
    /// The `github` context.
    pub(in super::super) fn github_value(&self) -> Value {
        let parts = [
            IdentityMembers(&self.run).to_members(),
            TriggerMembers(self).to_members(),
        ];
        let members = parts.iter().filter_map(Value::as_object).flatten();
        Value::Object(members.map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    /// The `env` context: the run's variables, then what setups exported.
    pub(in super::super) fn env_value(&self, effects: &EnvAndPath) -> Value {
        let given = self.env.0.iter().chain(&effects.env);
        Value::Object(
            given
                .map(|(k, v)| (k.0.clone(), Value::from(v.as_str())))
                .collect(),
        )
    }

    /// A process's env before a step adds its own: the run's, then the setups'.
    pub(in super::super) fn process_env(
        &self,
        effects: &EnvAndPath,
    ) -> ProcessEnv {
        let mut env = self.env.0.clone();
        env.extend(effects.env.clone());
        if !effects.path.is_empty() {
            let path = EnvVar::from("PATH");
            let dirs =
                effects.path.iter().rev().map(|d| d.display().to_string());
            let old = env.get(&path).cloned();
            let joined = dirs.chain(old).collect::<Vec<_>>().join(":");
            env.insert(path, joined);
        }
        env
    }
}
