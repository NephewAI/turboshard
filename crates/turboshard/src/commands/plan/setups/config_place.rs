//! Where in the config a setup problem is.

use miette::SourceSpan;
use turboshard_config::{
    CapabilityDefinition, KeyPath, LoadedConfig, SetupStep as ConfigStep,
};
use turboshard_setups::CheckError;

/// Where the error's setup sits: its step, or its `setup`, `steps` or name.
pub(super) fn find_error_place(
    loaded: &LoadedConfig,
    error: &CheckError,
) -> SourceSpan {
    let capabilities = KeyPath::from_root().with_key("capabilities");
    let capability = capabilities.with_key(error.capability.to_string());
    let setup_key = match loaded.config.capabilities.get(&error.capability) {
        Some(CapabilityDefinition::Action { .. }) => "setup",
        _ => "steps",
    };
    let path = find_step_index(loaded, error).map_or_else(
        || capability.with_key(setup_key),
        |at| capability.with_key("steps").with_key(at.to_string()),
    );
    loaded.source.key_span_at(&path)
}

/// The index of the capability's step that the error names by id.
fn find_step_index(loaded: &LoadedConfig, error: &CheckError) -> Option<usize> {
    let wanted = error.step.as_ref()?;
    let CapabilityDefinition::Steps { steps, .. } =
        loaded.config.capabilities.get(&error.capability)?
    else {
        return None;
    };
    let named =
        |step: &ConfigStep| step.id.as_ref().is_some_and(|id| &id.0 == wanted);
    steps.iter().position(named)
}
