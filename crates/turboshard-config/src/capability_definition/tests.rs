use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::CapabilityDefinition;

/// A key a capability may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum CapabilityKey {
    Host,
    Setup,
    Steps,
    After,
    Seconds,
    Post,
}

impl CapabilityKey {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Host => "host: true",
            Self::Setup => "setup: $/a",
            Self::Steps => "steps: [{ run: x }]",
            Self::After => "after: [a]",
            Self::Seconds => "setup-seconds: 3",
            Self::Post => "post: [{ run: x }]",
        }
    }
}

#[test]
fn a_capability_is_exactly_one_of_host_setup_and_steps() {
    check!()
        .with_type::<BTreeSet<CapabilityKey>>()
        .for_each(|keys| {
            let yaml: Vec<_> =
                keys.iter().map(|key| key.expected_line()).collect();
            let parsed = serde_yaml_ng::from_str::<CapabilityDefinition>(
                &yaml.join("\n"),
            );
            let kinds = [
                CapabilityKey::Host,
                CapabilityKey::Setup,
                CapabilityKey::Steps,
            ]
            .iter()
            .filter(|kind| keys.contains(kind))
            .count();
            let host_extras = keys.contains(&CapabilityKey::Host)
                && (keys.contains(&CapabilityKey::After)
                    || keys.contains(&CapabilityKey::Seconds));
            let post_without_steps = keys.contains(&CapabilityKey::Post)
                && !keys.contains(&CapabilityKey::Steps);
            let valid = kinds == 1 && !host_extras && !post_without_steps;
            assert_eq!(parsed.is_ok(), valid, "{yaml:?}");
        });
}
