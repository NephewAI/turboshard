//! The conversion of the config's capability setups into runner setups, and
//! their check against the checkout.

mod config_place;
mod located_check_errors;
mod setup_recipes;

use std::collections::BTreeMap;
use std::path::Path;

use itertools::Itertools as _;
use turboshard_plan::CapName;

pub use self::located_check_errors::LocatedCheckErrors;
use turboshard_config::{CapabilityDefinition, LoadedConfig};
use turboshard_setups::{CheckErrors, SetupPlan, SetupRecipe};

/// Builds a setup recipe for each capability that is not a host trait,
/// collecting every error.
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
    /// # Check Setups Against Checkout
    ///
    /// Checks every setup of the config against the checkout at `root`, placing
    /// each problem at its spot in the config file.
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
