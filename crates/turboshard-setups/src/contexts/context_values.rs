//! This module builds the `github` and `env` context values and the environment
//! of a process.

use super::{ProcessEnv, RunContext, SetupContexts};
use crate::running::exports::SetupExports;
use secrecy::ExposeSecret;
use serde_json::{Value, json};
use turboshard_plan::EnvVar;

impl RunContext {
    /// Returns the `github` members that say who ran the workflow and which run
    /// it is.
    fn identity_members(&self) -> Value {
        json!({
            "actor": self.actor,
            "job": self.job,
            "repository": self.repository,
            "repository_owner": self.repository_owner,
            "run_attempt": self.run_attempt.map(|n| n.0.to_string()),
            "run_id": self.run_id.map(|n| n.0.to_string()),
            "run_number": self.run_number.map(|n| n.0.to_string()),
            "triggering_actor": self.triggering_actor,
            "workflow": self.workflow,
        })
    }
}

impl SetupContexts {
    /// Returns the `github` members for the trigger, the token and the action.
    fn trigger_members(&self) -> Value {
        let run = &self.run;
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
            "event": self.event,
            "event_name": run.event_name,
            "event_path": shown(&run.event_path),
            "head_ref": run.head_ref,
            "ref": run.git_ref,
            "ref_name": run.ref_name,
            "server_url": run.server_url,
            "sha": run.sha,
            "token": self.token.as_ref().map(ExposeSecret::expose_secret),
            "workflow_ref": run.workflow_ref,
            "workspace": run.workspace.display().to_string(),
        })
    }

    /// Builds the `github` context.
    pub(in super::super) fn github_value(&self) -> Value {
        let parts = [self.run.identity_members(), self.trigger_members()];
        let members = parts.iter().filter_map(Value::as_object).flatten();
        Value::Object(members.map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    /// Builds the `env` context from the run's variables, then what the setups
    /// exported.
    pub(in super::super) fn env_value(&self, exports: &SetupExports) -> Value {
        let given = self.env.0.iter().chain(&exports.env);
        Value::Object(
            given
                .map(|(k, v)| (k.0.clone(), Value::from(v.as_str())))
                .collect(),
        )
    }

    /// Builds the environment of a process before a step adds its own, from the
    /// run's variables then the setups' exports.
    pub(in super::super) fn process_env(
        &self,
        exports: &SetupExports,
    ) -> ProcessEnv {
        let mut env = self.env.0.clone();
        env.extend(exports.env.clone());
        if !exports.path.is_empty() {
            let path = EnvVar::from("PATH");
            let dirs =
                exports.path.iter().rev().map(|d| d.display().to_string());
            let old = env.get(&path).cloned();
            let joined = dirs.chain(old).collect::<Vec<_>>().join(":");
            env.insert(path, joined);
        }
        env
    }
}
