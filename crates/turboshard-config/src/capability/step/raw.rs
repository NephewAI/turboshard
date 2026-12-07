//! The step as the file writes it, and its conversion into an action step or a
//! script step.

use std::collections::BTreeMap;

use serde::Deserialize;
use turboshard_plan::EnvVar;

use super::{ScalarText, SetupStep, StepAction, StepId, StepInput};
use crate::ConfigError;
use crate::capability::action::ActionRef;

/// The keys of a step as written; `uses` and `run` exclude each other.
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", default)]
pub(super) struct RawStep {
    /// The id that later steps use to read this step's outputs.
    id: Option<StepId>,
    /// The name that the log shows for the step.
    name: Option<String>,
    /// The step's `if` expression.
    #[serde(rename = "if")]
    condition: Option<String>,
    /// The action to run.
    uses: Option<ActionRef>,
    /// The inputs passed to the action.
    with: BTreeMap<StepInput, ScalarText>,
    /// The script text.
    run: Option<String>,
    /// The shell that runs the script.
    shell: Option<String>,
    /// The environment variables set for the step.
    env: BTreeMap<EnvVar, ScalarText>,
    /// The directory that the step runs in.
    working_directory: Option<String>,
    /// Whether the job ignores a failure of this step.
    continue_on_error: Option<ScalarText>,
    /// The number of minutes before GitHub cancels the step.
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
