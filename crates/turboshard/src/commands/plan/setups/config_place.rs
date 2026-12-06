//! Where in the config a setup problem is.

use turboshard_config::{
    CapabilityDefinition, ItemIndex, KeyPath, KeySpan, LoadedConfig,
    SetupStep as ConfigStep, SourceOffset,
};
use turboshard_setups::CheckError;
use turboshard_setups::protocol::SourcePlace;

/// Where the error's setup sits: its step, steps, action or capability.
pub(super) fn find_error_place(
    loaded: &LoadedConfig,
    error: &CheckError,
) -> SourcePlace {
    let capability = KeyPath::from_root()
        .with_key("capabilities")
        .with_key(error.capability.to_string());
    let paths = [
        find_step_path(loaded, error),
        Some(capability.with_key("setup")),
        Some(capability.with_key("steps")),
        Some(capability),
    ];
    let found = paths
        .into_iter()
        .flatten()
        .find_map(|path| loaded.spans.find_span(&path));
    let at = found.map_or(SourceOffset(0), |span: &KeySpan| span.key);
    loaded.source.locate_offset(&loaded.path, at)
}

/// The path of the capability's step that the error names by id.
fn find_step_path(
    loaded: &LoadedConfig,
    error: &CheckError,
) -> Option<KeyPath> {
    let wanted = error.step.as_ref()?.clone();
    let CapabilityDefinition::Steps { steps, .. } =
        loaded.config.capabilities.get(&error.capability)?
    else {
        return None;
    };
    let named =
        |step: &ConfigStep| step.id.as_ref().is_some_and(|id| id.0 == wanted);
    let at = steps.iter().position(named)?;
    let path = KeyPath::from_root().with_key("capabilities");
    let path = path
        .with_key(error.capability.to_string())
        .with_key("steps");
    Some(path.with_item(ItemIndex(at)))
}
