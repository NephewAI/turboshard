//! Properties of the capabilities a config defines.

use bolero::check;

use super::*;

#[test]
fn a_defined_name_has_its_kind_and_others_have_none() {
    check!().with_type::<(CapabilitySet, CapName)>().for_each(
        |(capabilities, name)| {
            let defined = capabilities.defined.get(name).copied();
            assert_eq!(capabilities.capability_kind(name), defined);
            let listed = capabilities.capability_names().contains(name);
            assert_eq!(listed, defined.is_some());
        },
    );
}

#[test]
fn a_built_in_host_is_a_host_unless_the_config_redefines_it() {
    check!()
        .with_type::<(CapabilitySet, DurationSeconds)>()
        .for_each(|(capabilities, seconds)| {
            let setup = CapabilityKind::Setup(*seconds);
            let redefined = BuiltinHost::ALL.iter().map(|host| {
                let name = host.cap_name();
                let mut own = capabilities.clone();
                own.defined.remove(&name);
                let before = (
                    own.capability_kind(&name),
                    own.capability_names().contains(&name),
                );
                own.defined.insert(name.clone(), setup);
                (before, own.capability_kind(&name))
            });
            let host = (Some(CapabilityKind::Host), true);
            assert!(
                redefined
                    .eq(BuiltinHost::ALL.iter().map(|_| (host, Some(setup))))
            );
        });
}

#[test]
fn the_setups_are_the_defined_capabilities_that_take_time() {
    check!()
        .with_type::<CapabilitySet>()
        .for_each(|capabilities| {
            let setups: Vec<(&CapName, DurationSeconds)> =
                capabilities.setup_capabilities().collect();
            capabilities.defined.iter().for_each(|(name, kind)| {
                let listed = setups.iter().find(|(each, _)| *each == name);
                let want = match kind {
                    CapabilityKind::Setup(seconds) => Some(*seconds),
                    CapabilityKind::Host => None,
                };
                assert_eq!(listed.map(|(_, seconds)| *seconds), want);
            });
            assert!(setups.len() <= capabilities.defined.len());
        });
}
