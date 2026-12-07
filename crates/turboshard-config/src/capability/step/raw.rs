//! A step as written, and how it becomes an action or a script.

use std::collections::BTreeMap;

use serde::Deserialize;
use turboshard_plan::EnvVar;

use super::{ScalarText, SetupStep, StepAction, StepId, StepInput};
use crate::ConfigError;
use crate::capability::action::ActionRef;

/// What a step holds: `uses` and `run` are exclusive.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawStep {
    /// The id later steps read outputs by.
    id: Option<StepId>,
    /// The name shown in the log.
    name: Option<String>,
    /// The step's `if`.
    #[serde(rename = "if")]
    condition: Option<String>,
    /// An action.
    uses: Option<ActionRef>,
    /// The action's inputs.
    with: BTreeMap<StepInput, ScalarText>,
    /// A script.
    run: Option<String>,
    /// The shell for the script.
    shell: Option<String>,
    /// Environment for the step.
    env: BTreeMap<EnvVar, ScalarText>,
    /// The directory it runs in.
    working_directory: Option<String>,
    /// Whether a failure is ignored.
    continue_on_error: Option<ScalarText>,
    /// Minutes before it is cancelled.
    timeout_minutes: Option<ScalarText>,
}

impl TryFrom<RawStep> for SetupStep {
    type Error = ConfigError;

    fn try_from(raw: RawStep) -> Result<Self, ConfigError> {
        let action = match (raw.uses, raw.run) {
            (None, None) => Err(ConfigError::NeitherUsesNorRun),
            (Some(_), Some(_)) => Err(ConfigError::BothUsesAndRun),
            (Some(_), None) if raw.shell.is_some() => {
                Err(ConfigError::ShellOnUses)
            }
            (None, Some(_)) if !raw.with.is_empty() => {
                Err(ConfigError::WithOnRun)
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
