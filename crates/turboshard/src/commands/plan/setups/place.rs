//! Where in the config a setup problem is.

use turboshard_config::{
    Capability, ItemIndex, KeyPath, Loaded, Offset, Span, Step as ConfigStep,
};
use turboshard_setups::CheckError;
use turboshard_setups::protocol::SourcePlace;

/// Where the error's setup sits: its step, steps, action or capability.
pub(super) fn place_of(loaded: &Loaded, error: &CheckError) -> SourcePlace {
    let capability = KeyPath::root()
        .key("capabilities")
        .key(error.capability.to_string());
    let paths = [
        step_path(loaded, error),
        Some(capability.key("setup")),
        Some(capability.key("steps")),
        Some(capability),
    ];
    let found = paths
        .into_iter()
        .flatten()
        .find_map(|path| loaded.spans.get(&path));
    let at = found.map_or(Offset(0), |span: &Span| span.key);
    loaded.source.location(&loaded.path, at)
}

/// The path of the capability's step that the error names by id.
fn step_path(loaded: &Loaded, error: &CheckError) -> Option<KeyPath> {
    let wanted = error.step.as_ref()?.clone();
    let Capability::Steps { steps, .. } =
        loaded.config.capabilities.get(&error.capability)?
    else {
        return None;
    };
    let named =
        |step: &ConfigStep| step.id.as_ref().is_some_and(|id| id.0 == wanted);
    let at = steps.iter().position(named)?;
    let path = KeyPath::root().key("capabilities");
    let path = path.key(error.capability.to_string()).key("steps");
    Some(path.item(ItemIndex(at)))
}
