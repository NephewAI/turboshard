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

/// A setup for each capability that isn't a host trait.
pub(super) fn to_setups(
    capabilities: &BTreeMap<CapName, Capability>,
) -> Result<Vec<Setup>, CheckErrors> {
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
    pub fn check(loaded: &Loaded, root: &Path) -> Result<SetupPlan, Self> {
        let placed = |errors: CheckErrors| Self::placed(loaded, errors);
        let setups = to_setups(&loaded.config.capabilities).map_err(placed)?;
        SetupPlan::check(setups, root).map_err(placed)
    }
}
