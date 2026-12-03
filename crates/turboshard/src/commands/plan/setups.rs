//! The config's setups, converted for the runner and checked early.

mod convert;
mod located;
mod place;

use std::collections::BTreeMap;
use std::path::Path;

use turboshard_plan::CapName;

pub use self::located::{LocatedSetupProblems, SetupProblems};
use turboshard_config::{CapabilityDefinition, LoadedConfig};
use turboshard_setups::{CheckErrors, SetupPlan, SetupRecipe};

/// A setup for each capability that isn't a host trait.
pub(super) fn to_setups(
    capabilities: &BTreeMap<CapName, CapabilityDefinition>,
) -> Result<Vec<SetupRecipe>, CheckErrors> {
    let converted: Vec<_> = capabilities
        .iter()
        .map(|(name, capability)| convert::to_setup(name, capability))
        .collect();
    let errors: Vec<_> = converted
        .iter()
        .filter_map(|each| each.as_ref().err().cloned())
        .collect();
    if errors.is_empty() {
        Ok(converted.into_iter().flatten().flatten().collect())
    } else {
        Err(CheckErrors(errors))
    }
}

impl SetupProblems {
    /// Checks every setup of the config against the checkout at `root`.
    pub fn check_against_checkout(
        loaded: &LoadedConfig,
        root: &Path,
    ) -> Result<SetupPlan, Self> {
        let placed =
            |errors: CheckErrors| Self::from_config_errors(loaded, errors);
        let setups = to_setups(&loaded.config.capabilities).map_err(placed)?;
        SetupPlan::check_setups(setups, root).map_err(placed)
    }
}
