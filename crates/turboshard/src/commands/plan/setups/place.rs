//! Where in the config a setup problem is.

use super::Recipes;
use crate::actions::protocol::SourcePlace;
use crate::actions::setups::CheckError;
use crate::config::{
    Capability, ItemIndex, KeyPath, Loaded, Offset, Span, Step as ConfigStep,
};

impl Recipes<'_> {
    /// Where the error's setup sits: its step, steps, action or capability.
    pub(super) fn place(loaded: &Loaded, error: &CheckError) -> SourcePlace {
        let capability = KeyPath::root()
            .key("capabilities")
            .key(error.capability.to_string());
        let paths = [
            Self::step_path(loaded, error),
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
        let wanted = error.step.as_ref()?.to_string();
        let Capability::Steps { steps, .. } =
            loaded.config.capabilities.get(&error.capability)?
        else {
            return None;
        };
        let named = |step: &ConfigStep| {
            step.id.as_ref().is_some_and(|id| id.to_string() == wanted)
        };
        let at = steps.iter().position(named)?;
        let path = KeyPath::root().key("capabilities");
        let path = path.key(error.capability.to_string()).key("steps");
        Some(path.item(ItemIndex(at)))
    }
}
