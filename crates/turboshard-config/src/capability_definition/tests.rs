use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::CapabilityDefinition;

/// A key a capability may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum CapabilityKey {
    Host,
    Steps,
    After,
    Seconds,
    Post,
    Stray,
}

impl CapabilityKey {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Host => "host: true",
            Self::Steps => "steps: [{ run: x }]",
            Self::After => "after: [a]",
            Self::Seconds => "setup-seconds: 3",
            Self::Post => "post: [{ run: x }]",
            Self::Stray => "stray: 1",
        }
    }
}

#[test]
fn a_capability_has_exactly_one_kind_and_no_stray_key() {
    check!()
        .with_type::<BTreeSet<CapabilityKey>>()
        .for_each(|keys| {
            let yaml: Vec<_> =
                keys.iter().map(|key| key.expected_line()).collect();
            let parsed = serde_yaml_ng::from_str::<CapabilityDefinition>(
                &yaml.join("\n"),
            );
            let kinds = [CapabilityKey::Host, CapabilityKey::Steps]
                .iter()
                .filter(|kind| keys.contains(kind))
                .count();
            let stray = keys.contains(&CapabilityKey::Stray);
            assert_eq!(parsed.is_ok(), kinds == 1 && !stray, "{yaml:?}");
        });
}
