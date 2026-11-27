//! The config's setups, converted for the runner and checked early.

mod convert;
mod located;
mod place;

use std::collections::BTreeMap;
use std::path::Path;

use turboshard_plan::CapName;

pub use self::located::{Located, SetupProblems};
use crate::actions::setups::{CheckErrors, Setup, SetupPlan};
use crate::config::{Capability, Loaded};

/// The config's capabilities, as the setups' runner takes them.
#[derive(Debug, Clone, Copy)]
pub struct Recipes<'a>(pub &'a BTreeMap<CapName, Capability>);

impl TryFrom<Recipes<'_>> for Vec<Setup> {
    type Error = CheckErrors;

    /// A setup for each capability that isn't a host trait.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use turboshard::actions::setups::Setup;
    /// use turboshard::commands::Recipes;
    /// use turboshard::config::Capability;
    /// use turboshard_plan::CapName;
    ///
    /// let linux = CapName::from("linux");
    /// let host: BTreeMap<_, _> = [(linux, Capability::Host)].into();
    /// assert!(Vec::<Setup>::try_from(Recipes(&host)).unwrap().is_empty());
    /// ```
    fn try_from(recipes: Recipes<'_>) -> Result<Self, CheckErrors> {
        let mut setups = Vec::new();
        let mut errors = Vec::new();
        for (name, capability) in recipes.0 {
            match Recipes::setup(name, capability) {
                Ok(setup) => setups.extend(setup),
                Err(error) => errors.push(error),
            }
        }
        if errors.is_empty() {
            Ok(setups)
        } else {
            Err(CheckErrors(errors))
        }
    }
}

impl Recipes<'_> {
    /// Checks every setup against the checkout at `root`.
    pub fn check(
        loaded: &Loaded,
        root: &Path,
    ) -> Result<SetupPlan, SetupProblems> {
        let recipes = Recipes(&loaded.config.capabilities);
        let setups = Vec::<Setup>::try_from(recipes)
            .map_err(|errors| SetupProblems::placed(loaded, errors))?;
        SetupPlan::check(setups, root)
            .map_err(|errors| SetupProblems::placed(loaded, errors))
    }
}
