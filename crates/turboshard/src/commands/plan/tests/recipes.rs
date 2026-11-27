//! Capabilities become setups.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;
use bolero_generator::produce;
use turboshard_plan::CapName;

use crate::actions::setups::{CheckError, Problem, Setup};
use crate::commands::Recipes;
use crate::config::Capability;

#[test]
fn capabilities_become_a_setup_each_unless_they_are_host_traits() {
    let capabilities = produce::<BTreeMap<CapName, Capability>>()
        .with()
        .len(0usize..=3);
    check!()
        .with_generator(capabilities)
        .for_each(|capabilities| {
            match Vec::<Setup>::try_from(Recipes(capabilities)) {
                Ok(setups) => {
                    let named: BTreeSet<_> =
                        setups.iter().map(|each| &each.capability).collect();
                    let wanted: BTreeSet<_> = capabilities
                        .iter()
                        .filter(|(_, each)| !matches!(each, Capability::Host))
                        .map(|(name, _)| name)
                        .collect();
                    assert_eq!(named, wanted);
                }
                Err(errors) => {
                    let unsupported = |each: &CheckError| {
                        matches!(each.problem, Problem::Unsupported { .. })
                    };
                    assert!(errors.0.iter().all(unsupported));
                }
            }
        });
}
