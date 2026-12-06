//! The `scope` input: which tasks a run keeps, over the config's `select.run`.

use std::fmt;

use bolero_generator::TypeGenerator;
use serde::Deserialize;
use turboshard_plan::{SelectRun, SelectSettings};

use super::PlanInputs;

/// The `scope` input: every planned task, or only the affected ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TypeGenerator)]
#[serde(rename_all = "kebab-case")]
pub enum ScopeInput {
    /// Every planned task.
    All,
    /// Tasks in the file-based affected scope.
    Affected,
}

impl fmt::Display for ScopeInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::All => f.write_str("all"),
            Self::Affected => f.write_str("affected"),
        }
    }
}

impl From<ScopeInput> for SelectRun {
    fn from(scope: ScopeInput) -> Self {
        match scope {
            ScopeInput::All => Self::All,
            ScopeInput::Affected => Self::Affected,
        }
    }
}

impl PlanInputs {
    /// The run's selection: the scope input when given, else the config's.
    #[must_use]
    pub(crate) fn pick_run(&self, config: SelectRun) -> SelectRun {
        self.scope.map_or(config, SelectRun::from)
    }

    /// The selection with the run the scope input chooses.
    #[must_use]
    pub(crate) fn with_scope(
        &self,
        settings: SelectSettings,
    ) -> SelectSettings {
        SelectSettings {
            run: self.pick_run(settings.run),
            ..settings
        }
    }
}

#[cfg(test)]
mod tests;
