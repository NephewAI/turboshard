//! The property that a capacity accepts exactly one probe key plus its optional
//! keys.

use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use crate::RunnerCapacity;

/// A key that a capacity may hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, TypeGenerator)]
enum CapacityKey {
    Group,
    Repo,
    Labels,
    Reserve,
}

impl CapacityKey {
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
        .with_type::<BTreeSet<CapacityKey>>()
        .for_each(|keys| {
            let yaml: Vec<_> =
                keys.iter().map(|key| key.expected_line()).collect();
            let parsed =
                serde_yaml_ng::from_str::<RunnerCapacity>(&yaml.join("\n"));
            let probes = [CapacityKey::Group, CapacityKey::Repo]
                .iter()
                .filter(|probe| keys.contains(probe))
                .count();
            assert_eq!(parsed.is_ok(), probes == 1, "{yaml:?}");
        });
}
