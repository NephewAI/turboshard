//! The config's setups, converted for the runner and checked early.

mod config_place;
mod located_check_errors;
mod setup_recipes;

use std::collections::BTreeMap;
use std::path::Path;

use itertools::Itertools as _;
use turboshard_plan::CapName;

pub use self::located_check_errors::{LocatedCheckError, LocatedCheckErrors};
use turboshard_config::{CapabilityDefinition, LoadedConfig};
use turboshard_setups::{CheckErrors, SetupPlan, SetupRecipe};

/// A setup for each capability that isn't a host trait.
pub(super) fn collect_setup_recipes(
    capabilities: &BTreeMap<CapName, CapabilityDefinition>,
) -> Result<Vec<SetupRecipe>, CheckErrors> {
    let (recipes, errors): (Vec<_>, Vec<_>) = capabilities
        .iter()
        .map(|(name, capability)| {
            setup_recipes::build_setup_recipe(name, capability)
        })
        .partition_result();
    if errors.is_empty() {
        Ok(recipes.into_iter().flatten().collect())
    } else {
        Err(CheckErrors(errors))
    }
}

impl LocatedCheckErrors {
    /// Checks every setup of the config against the checkout at `root`.
    pub fn check_against_checkout(
        loaded: &LoadedConfig,
        root: &Path,
    ) -> Result<SetupPlan, Self> {
        let placed =
            |errors: CheckErrors| Self::from_config_errors(loaded, errors);
        let setups = collect_setup_recipes(&loaded.config.capabilities)
            .map_err(placed)?;
        SetupPlan::check_setups(setups, root).map_err(placed)
    }
}
