//! Properties of which host needs let tasks share a unit.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;

/// A built-in host a task may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum Host {
    /// Linux runners.
    Linux,
    /// macOS runners.
    Macos,
}

impl Host {
    /// The tag that needs this host.
    fn needing_tag(self) -> TaskTag {
        let name = match self {
            Self::Linux => "linux",
            Self::Macos => "macos",
        };
        TaskTag::Needs(CapName::from(name))
    }
}

#[test]
fn tasks_sharing_a_heavy_prerequisite_share_a_unit_only_when_hosts_match() {
    check!()
        .with_type::<(Option<Host>, Option<Host>)>()
        .exhaustive()
        .for_each(|(first, second)| {
            let base = PlanRequest::sharing_a_prerequisite(
                DurationSeconds(60),
                DurationSeconds(10),
            );
            let pool = RunnerPool {
                has: vec![CapName::from("linux"), CapName::from("macos")],
                ..RunnerPool::plain_pool()
            };
            let hosts = [*first, *second].into_iter();
            let tasks = base.tasks.clone().into_iter().zip(hosts.chain([None]));
            let tasks = tasks.map(|((id, task), host)| {
                let tags = host.map(Host::needing_tag).into_iter().collect();
                (id, TurboTask { tags, ..task })
            });
            let request = PlanRequest {
                tasks: tasks.collect(),
                pools: vec![pool],
                ..base
            };
            let Ok(plan) = request.plan_shards() else {
                return;
            };
            let together = plan.units.iter().any(|unit| unit.tasks.len() == 2);
            assert_eq!(together, first == second);
        });
}
