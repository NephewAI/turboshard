//! The lookup of the config file position that a setup problem points at.

use miette::SourceSpan;
use turboshard_config::{
    CapabilityDefinition, KeyPath, LoadedConfig, SetupStep as ConfigStep,
};
use turboshard_setups::CheckError;

/// Where the config lists a kind of setup: under `capabilities` or under
/// `plan-hooks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SetupSection {
    /// The setups of the capabilities.
    Capabilities,
    /// The steps of the plan hooks.
    PlanHooks,
}

impl SetupSection {
    /// The top-level key of the section.
    const fn key_name(self) -> &'static str {
        match self {
            Self::Capabilities => "capabilities",
            Self::PlanHooks => "plan-hooks",
        }
    }

    /// Lists the steps of the setup that the error names.
    fn listed_steps<'a>(
        self,
        loaded: &'a LoadedConfig,
        error: &CheckError,
    ) -> Option<&'a [ConfigStep]> {
        let config = &loaded.config;
        match self {
            Self::Capabilities => config
                .capabilities
                .get(&error.capability)
                .map(CapabilityDefinition::listed_steps),
            Self::PlanHooks => config
                .plan_hooks
                .get(&error.capability)
                .map(|hook| hook.steps.as_slice()),
        }
    }
}

/// Finds the span in the config file of the failing step, or of the setup's
/// `steps` key when no step is named.
pub(super) fn find_error_place(
    loaded: &LoadedConfig,
    error: &CheckError,
    section: SetupSection,
) -> SourceSpan {
    let root = KeyPath::default().with_key(section.key_name());
    let setup = root.with_key(error.capability.to_string());
    let path = find_step_index(loaded, error, section).map_or_else(
        || setup.with_key("steps"),
        |at| setup.with_key("steps").with_key(at.to_string()),
    );
    loaded.source.key_span_at(&path)
}

/// Finds the index of the setup's step that the error names by its id.
fn find_step_index(
    loaded: &LoadedConfig,
    error: &CheckError,
    section: SetupSection,
) -> Option<usize> {
    let wanted = error.step.as_ref()?;
    let steps = section.listed_steps(loaded, error)?;
    let named =
        |step: &ConfigStep| step.step_id().is_some_and(|id| &id.0 == wanted);
    steps.iter().position(named)
}
