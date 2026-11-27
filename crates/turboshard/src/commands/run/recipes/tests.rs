//! Properties of the config's capabilities as setups.

use std::collections::BTreeMap;

use bolero::check;
use bolero_generator::produce;

use super::*;

#[test]
fn every_capability_but_a_host_trait_makes_a_setup_or_names_the_one_that_cant()
{
    let generator = produce::<BTreeMap<CapName, Capability>>()
        .with()
        .len(0usize..=3);
    check!().with_generator(generator).for_each(|capabilities| {
        let wanted: Vec<&CapName> = capabilities
            .iter()
            .filter(|(_, capability)| **capability != Capability::Host)
            .map(|(name, _)| name)
            .collect();
        match Recipes(capabilities).setups() {
            Ok(made) => {
                let names: Vec<&CapName> =
                    made.iter().map(|setup| &setup.capability).collect();
                assert_eq!(names, wanted);
            }
            Err(RunError::Recipe { capability, .. }) => {
                let named = |name: &&CapName| {
                    name.to_string() == capability.to_string()
                };
                assert!(wanted.iter().any(named));
            }
            Err(other) => assert_eq!(other.to_string(), ""),
        }
    });
}
