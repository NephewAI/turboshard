//! A step as written, and how it becomes an action or a script.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use turboshard_plan::EnvVar;

use super::{ScalarText, Step, StepAction, StepError};
use crate::config::action_ref::ActionRef;
use crate::config::text::{
    Script, ShellName, StepCondition, StepId, StepInput, StepName,
    WorkingDirectory,
};

/// A step as written: every key optional.
#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawStep {
    /// The id later steps read outputs by.
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<StepId>,
    /// The name shown in the log.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<StepName>,
    /// The step's `if`.
    #[serde(rename = "if", skip_serializing_if = "Option::is_none")]
    condition: Option<StepCondition>,
    /// An action: `$/path`, or `owner/repo[/path]@<sha>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    uses: Option<ActionRef>,
    /// The action's inputs.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    with: BTreeMap<StepInput, ScalarText>,
    /// A script.
    #[serde(skip_serializing_if = "Option::is_none")]
    run: Option<Script>,
    /// The shell for the script.
    #[serde(skip_serializing_if = "Option::is_none")]
    shell: Option<ShellName>,
    /// Environment for the step.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    #[serde(skip_serializing_if = "Option::is_none")]
    working_directory: Option<WorkingDirectory>,
    /// Whether a failure is ignored.
    #[serde(skip_serializing_if = "Option::is_none")]
    continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout_minutes: Option<ScalarText>,
}

impl TryFrom<RawStep> for Step {
    type Error = StepError;

    fn try_from(raw: RawStep) -> Result<Self, StepError> {
        let action = match (raw.uses, raw.run) {
            (None, None) => Err(StepError::Neither),
            (Some(_), Some(_)) => Err(StepError::Both),
            (Some(_), None) if raw.shell.is_some() => {
                Err(StepError::ShellOnUses)
            }
            (None, Some(_)) if !raw.with.is_empty() => {
                Err(StepError::WithOnRun)
            }
            (Some(uses), None) => Ok(StepAction::Uses {
                uses,
                with: raw.with,
            }),
            (None, Some(run)) => Ok(StepAction::Run {
                run,
                shell: raw.shell,
            }),
        }?;
        Ok(Self {
            id: raw.id,
            name: raw.name,
            condition: raw.condition,
            action,
            env: raw.env,
            working_directory: raw.working_directory,
            continue_on_error: raw.continue_on_error,
            timeout_minutes: raw.timeout_minutes,
        })
    }
}

impl From<&Step> for RawStep {
    fn from(step: &Step) -> Self {
        let mut raw = Self {
            id: step.id.clone(),
            name: step.name.clone(),
            condition: step.condition.clone(),
            env: step.env.clone(),
            working_directory: step.working_directory.clone(),
            continue_on_error: step.continue_on_error.clone(),
            timeout_minutes: step.timeout_minutes.clone(),
            ..Self::default()
        };
        match &step.action {
            StepAction::Uses { uses, with } => {
                raw.uses = Some(uses.clone());
                raw.with.clone_from(with);
            }
            StepAction::Run { run, shell } => {
                raw.run = Some(run.clone());
                raw.shell.clone_from(shell);
            }
        }
        raw
    }
}

impl Serialize for Step {
    fn serialize<S: Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        RawStep::from(self).serialize(out)
    }
}

impl<'de> Deserialize<'de> for Step {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let raw = RawStep::deserialize(de)?;
        Self::try_from(raw).map_err(de::Error::custom)
    }
}
