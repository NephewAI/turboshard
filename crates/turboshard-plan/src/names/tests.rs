//! Properties of the name newtypes.

use bolero::check;

use super::*;
use crate::capability_set::{CapabilityKind, CapabilitySet};

#[test]
fn a_name_keeps_its_text_whichever_way_it_is_made() {
    check!().with_type::<String>().for_each(|text| {
        let owned = CapName::from(text.clone());
        assert_eq!(owned, CapName::from(text.as_str()));
        assert_eq!(&owned.0, text);
        assert_eq!(&owned.to_string(), text);
    });
}

#[test]
fn a_built_in_host_is_a_host_whatever_the_config_says() {
    check!()
        .with_type::<CapabilitySet>()
        .for_each(|capabilities| {
            assert!(BUILTIN_HOSTS.iter().all(|host| {
                let name = CapName::from(*host);
                let kind = capabilities.capability_kind(&name);
                let own = capabilities.defined.get(&name).copied();
                kind == own.or(Some(CapabilityKind::Host))
                    && capabilities.capability_names().contains(&name)
            }));
        });
}

#[test]
fn the_built_in_hosts_have_distinct_names() {
    check!()
        .with_type::<(u8, u8)>()
        .for_each(|(first, second)| {
            let count = BUILTIN_HOSTS.len();
            let pick = |at: u8| usize::from(at).checked_rem(count).unwrap_or(0);
            let (first, second) = (pick(*first), pick(*second));
            let names = (BUILTIN_HOSTS.get(first), BUILTIN_HOSTS.get(second));
            assert_eq!(names.0 == names.1, first == second);
        });
}
