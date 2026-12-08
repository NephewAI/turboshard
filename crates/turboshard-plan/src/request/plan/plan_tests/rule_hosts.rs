//! Property tests for which host needs let tasks share a unit.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;

/// A built-in host capability that a task may need.
#[derive(Debug, Clone, Copy, PartialEq, Eq, TypeGenerator)]
enum RuleHost {
    /// The Linux host.
    Linux,
    /// The macOS host.
    Macos,
}

impl From<RuleHost> for TaskTag {
    /// Returns the tag that needs this host.
    fn from(host: RuleHost) -> Self {
        let name = match host {
            RuleHost::Linux => "linux",
            RuleHost::Macos => "macos",
        };
        TaskTag::Needs(CapName::from(name))
    }
}

#[test]
fn tasks_sharing_a_heavy_prerequisite_share_a_unit_only_when_hosts_match() {
    check!()
        .with_type::<(Option<RuleHost>, Option<RuleHost>)>()
        .exhaustive()
        .for_each(|(first, second)| {
            let base = PlanRequest::sharing_a_prerequisite(
                Duration::from_secs(60),
                Duration::from_secs(10),
            );
            let pool = RunnerPool {
                has: vec![CapName::from("linux"), CapName::from("macos")],
                ..RunnerPool::plain_pool()
            };
            let mut hosts = [*first, *second].into_iter().chain([None]);
            let tasks = base.tasks.clone().map_tasks(|_, task| {
                let host = hosts.next().flatten();
                let tags = host.map(TaskTag::from).into_iter().collect();
                TurboTask { tags, ..task }
            });
            let request = PlanRequest {
                tasks,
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
