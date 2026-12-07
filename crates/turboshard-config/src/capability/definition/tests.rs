use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::CapabilityDefinition;

/// A key that a capability may hold.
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
fn a_capability_is_a_host_alone_or_steps_with_its_own_keys() {
    check!()
        .with_type::<BTreeSet<CapabilityKey>>()
        .for_each(|keys| {
            let yaml: Vec<_> =
                keys.iter().map(|key| key.expected_line()).collect();
            let parsed = serde_yaml_ng::from_str::<CapabilityDefinition>(
                &yaml.join("\n"),
            );
            let stray = keys.contains(&CapabilityKey::Stray);
            let host_alone = *keys == BTreeSet::from([CapabilityKey::Host]);
            let steps = keys.contains(&CapabilityKey::Steps)
                && !keys.contains(&CapabilityKey::Host)
                && !stray;
            assert_eq!(parsed.is_ok(), host_alone || steps, "{yaml:?}");
        });
}

#[test]
fn a_capability_lists_the_steps_it_was_written_with_and_a_host_none() {
    check!()
        .with_generator(1..4usize)
        .exhaustive()
        .for_each(|count| {
            let steps = vec!["{ run: x }"; *count].join(", ");
            let run = serde_yaml_ng::from_str::<CapabilityDefinition>(
                &format!("steps: [{steps}]"),
            );
            let host =
                serde_yaml_ng::from_str::<CapabilityDefinition>("host: true");
            assert_eq!(
                run.map(|run| run.listed_steps().len()).ok(),
                Some(*count)
            );
            assert_eq!(
                host.map(|host| host.listed_steps().len()).ok(),
                Some(0)
            );
        });
}
