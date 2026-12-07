//! The lookup of the config file position that a setup problem points at.

use miette::SourceSpan;
use turboshard_config::{KeyPath, LoadedConfig, SetupStep as ConfigStep};
use turboshard_setups::CheckError;

/// Finds the span in the config file of the failing step, or of the
/// capability's `steps` key when no step is named.
pub(super) fn find_error_place(
    loaded: &LoadedConfig,
    error: &CheckError,
) -> SourceSpan {
    let capabilities = KeyPath::default().with_key("capabilities");
    let capability = capabilities.with_key(error.capability.to_string());
    let path = find_step_index(loaded, error).map_or_else(
        || capability.with_key("steps"),
        |at| capability.with_key("steps").with_key(at.to_string()),
    );
    loaded.source.key_span_at(&path)
}

/// Finds the index of the capability's step that the error names by its id.
fn find_step_index(loaded: &LoadedConfig, error: &CheckError) -> Option<usize> {
    let wanted = error.step.as_ref()?;
    let capability = loaded.config.capabilities.get(&error.capability)?;
    let named =
        |step: &ConfigStep| step.id.as_ref().is_some_and(|id| &id.0 == wanted);
    capability.listed_steps().iter().position(named)
}
