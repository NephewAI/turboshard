//! Properties of the capabilities a config defines.

use bolero::check;

use super::*;

#[test]
fn a_defined_name_has_its_kind_and_others_have_none() {
    check!().with_type::<(Capabilities, CapName)>().for_each(
        |(capabilities, name)| {
            let defined = capabilities.defined.get(name).copied();
            assert_eq!(capabilities.kind(name), defined);
            let listed = capabilities.names().contains(name);
            assert_eq!(listed, defined.is_some());
        },
    );
}

#[test]
fn a_built_in_host_is_a_host_unless_the_config_redefines_it() {
    check!().with_type::<(Capabilities, Seconds)>().for_each(
        |(capabilities, seconds)| {
            for host in BuiltinHost::ALL {
                let name = host.name();
                let mut own = capabilities.clone();
                own.defined.remove(&name);
                assert_eq!(own.kind(&name), Some(CapabilityKind::Host));
                assert!(own.names().contains(&name));
                let setup = CapabilityKind::Setup(*seconds);
                own.defined.insert(name.clone(), setup);
                assert_eq!(own.kind(&name), Some(setup));
            }
        },
    );
}

#[test]
fn the_setups_are_the_defined_capabilities_that_take_time() {
    check!()
        .with_type::<Capabilities>()
        .for_each(|capabilities| {
            let setups: Vec<(&CapName, Seconds)> =
                capabilities.setups().collect();
            for (name, kind) in &capabilities.defined {
                let listed = setups.iter().find(|(each, _)| *each == name);
                let want = match kind {
                    CapabilityKind::Setup(seconds) => Some(*seconds),
                    CapabilityKind::Host => None,
                };
                assert_eq!(listed.map(|(_, seconds)| *seconds), want);
            }
            assert!(setups.len() <= capabilities.defined.len());
        });
}
