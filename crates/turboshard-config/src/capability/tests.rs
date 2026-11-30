use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::{ActionRef, ActionRefError, ResolvedCapability, RunnerCapacity};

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
            let parsed =
                serde_yaml_ng::from_str::<ResolvedCapability>(&yaml.join("\n"));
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

/// A key a capacity may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum CapabilityPart {
    Group,
    Repo,
    Labels,
    Reserve,
}

impl CapabilityPart {
    fn expected_line(self) -> &'static str {
        match self {
            Self::Group => "runner-group: box",
            Self::Repo => "repo-runners: true",
            Self::Labels => "labels: [a]",
            Self::Reserve => "reserve: 1",
        }
    }
}

#[test]
fn a_capacity_has_exactly_one_probe() {
    check!()
        .with_type::<BTreeSet<CapabilityPart>>()
        .for_each(|parts| {
            let yaml: Vec<_> =
                parts.iter().map(|part| part.expected_line()).collect();
            let parsed =
                serde_yaml_ng::from_str::<RunnerCapacity>(&yaml.join("\n"));
            let probes = [CapabilityPart::Group, CapabilityPart::Repo]
                .iter()
                .filter(|probe| parts.contains(probe))
                .count();
            assert_eq!(parsed.is_ok(), probes == 1, "{yaml:?}");
        });
}

#[test]
fn an_action_reads_back_as_written_and_a_tag_is_refused() {
    check!().with_type::<ActionRef>().for_each(|action| {
        let written = action.to_string();
        assert_eq!(&written.parse::<ActionRef>()?, action);
        if let ActionRef::Remote { sha, .. } = action {
            let tagged = written.replace(&sha.0, "v4");
            assert!(tagged.parse::<ActionRef>().is_err(), "{tagged}");
        }
        Ok::<(), ActionRefError>(())
    });
}
