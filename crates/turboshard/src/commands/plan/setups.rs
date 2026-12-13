//! The conversion of the config's capability setups and plan hooks into runner
//! setups, and their check against the checkout.

mod config_place;
mod located_check_errors;
mod setup_recipes;

use std::collections::BTreeMap;

use itertools::Itertools as _;
use turboshard_plan::CapName;

use self::config_place::SetupSection;
pub use self::located_check_errors::LocatedCheckErrors;
use turboshard_config::{CapabilityDefinition, LoadedConfig, PlanHook};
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

/// Builds a setup recipe for each plan hook, collecting every error.
fn collect_hook_recipes(
    hooks: &BTreeMap<CapName, PlanHook>,
) -> Result<Vec<SetupRecipe>, CheckErrors> {
    let (recipes, errors): (Vec<_>, Vec<_>) = hooks
        .iter()
        .map(|(name, hook)| setup_recipes::build_hook_recipe(name, hook))
        .partition_result();
    if errors.is_empty() {
        Ok(recipes)
    } else {
        Err(CheckErrors(errors))
    }
}

impl LocatedCheckErrors {
    /// # Check Setups Against Checkout
    ///
    /// Checks every setup of the config, placing
    /// each problem at its spot in the config file.
    pub fn check_against_checkout(
        loaded: &LoadedConfig,
    ) -> Result<SetupPlan, Self> {
        let placed = |errors: CheckErrors| {
            Self::from_config_errors(loaded, errors, SetupSection::Capabilities)
        };
        let setups = collect_setup_recipes(&loaded.config.capabilities)
            .map_err(placed)?;
        SetupPlan::check_setups(setups).map_err(placed)
    }

    /// # Check Plan Hooks Against Checkout
    ///
    /// Checks the steps of every plan hook, placing each problem at its spot
    /// in the config file.
    pub fn check_hooks_against_checkout(
        loaded: &LoadedConfig,
    ) -> Result<SetupPlan, Self> {
        let placed = |errors: CheckErrors| {
            Self::from_config_errors(loaded, errors, SetupSection::PlanHooks)
        };
        let hooks =
            collect_hook_recipes(&loaded.config.plan_hooks).map_err(placed)?;
        SetupPlan::check_setups(hooks).map_err(placed)
    }
}
