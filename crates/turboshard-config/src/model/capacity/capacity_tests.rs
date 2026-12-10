//! The property that a capacity accepts exactly one probe key plus its optional
//! keys.

use std::collections::BTreeSet;

use bolero::{TypeGenerator, check};

use turboshard_plan::Label;

use crate::{CapacityProbe, RunnerCapacity};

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
                serde_saphyr::from_str::<RunnerCapacity>(&yaml.join("\n"));
            let probes = [CapacityKey::Group, CapacityKey::Repo]
                .iter()
                .filter(|probe| keys.contains(probe))
                .count();
            assert_eq!(parsed.is_ok(), probes == 1, "{yaml:?}");
        });
}

#[test]
fn queued_jobs_are_found_by_the_labels_or_else_by_the_groups_name() {
    check!().with_type::<RunnerCapacity>().for_each(|capacity| {
        let want: Vec<Label> = match &capacity.probe {
            _ if !capacity.labels.is_empty() => capacity.labels.clone(),
            CapacityProbe::RunnerGroup(group) => {
                vec![Label::from(group.clone())]
            }
            CapacityProbe::RepoRunners(_) => vec![],
        };
        assert_eq!(capacity.queue_labels(), want);
    });
}
