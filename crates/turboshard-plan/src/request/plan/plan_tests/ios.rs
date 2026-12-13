//! Property test over Nephew's iOS tasks, which span Linux pools and a Mac
//! pool.

use std::time::Duration;

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::runners::capabilities::{CapabilityKind, CapabilitySet};
use crate::shards::plan::PlannedTask;

/// What a task of Nephew's iOS graph is.
#[derive(Clone, Copy, PartialEq)]
enum IosKind {
    /// A task that runs on Linux and stages what the Mac builds from.
    Linux,
    /// A task that runs on the Mac.
    Mac,
    /// A task with no script that only names its dependencies.
    Rollup,
}

/// One task of Nephew's iOS graph.
struct IosTask {
    /// The workspace package.
    package: &'static str,
    /// The task's name in that package.
    name: &'static str,
    /// The dependencies, as positions in `IOS_GRAPH`.
    deps: &'static [usize],
    /// What the task is.
    kind: IosKind,
    /// The capabilities the task's `needs:` tags name.
    needs: &'static [&'static str],
}

impl IosTask {
    /// Returns the planner's task, tagged as Nephew would tag it.
    fn to_turbo_task(&self, tagged: bool) -> TurboTask {
        let is_tagged = tagged || self.kind == IosKind::Mac;
        let names = self.needs.iter().filter(|_| is_tagged);
        let tags = names
            .map(|name| TaskTag::Needs(CapName::from(*name)))
            .collect();
        let script = match self.kind {
            IosKind::Rollup => ScriptPresence::Absent,
            _ => ScriptPresence::Present,
        };
        let deps = self.deps.iter().copied().map(TaskIndex).collect();
        TurboTask {
            tags,
            script,
            hash: Some(TaskHash::from(self.name)),
            ..TurboTask::plain_task(deps, ListingStatus::Listed)
        }
    }
}

/// Nephew's iOS tasks in id order, from `apps/phone/turbo.json` and the app
/// it stages from.
const IOS_GRAPH: [IosTask; 8] = [
    IosTask {
        package: "@nephew/app",
        name: "build",
        deps: &[],
        kind: IosKind::Linux,
        needs: &["next-cache"],
    },
    IosTask {
        package: "@nephew/app",
        name: "build:phone-web",
        deps: &[0],
        kind: IosKind::Linux,
        needs: &["x64"],
    },
    IosTask {
        package: "@nephew/phone",
        name: "build:ios",
        deps: &[4],
        kind: IosKind::Mac,
        needs: &["macos", "xcode", "simulator"],
    },
    IosTask {
        package: "@nephew/phone",
        name: "check:phone",
        deps: &[2, 7],
        kind: IosKind::Rollup,
        needs: &[],
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:config",
        deps: &[1, 6],
        kind: IosKind::Linux,
        needs: &["linux"],
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:flows",
        deps: &[],
        kind: IosKind::Linux,
        needs: &["linux", "xorriso"],
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:native",
        deps: &[],
        kind: IosKind::Linux,
        needs: &["linux"],
    },
    IosTask {
        package: "@nephew/phone",
        name: "test:ios",
        deps: &[2, 5],
        kind: IosKind::Mac,
        needs: &["macos", "wda"],
    },
];

/// Whether the Linux tasks say what they need, and which tasks the cache
/// already holds.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct IosCase {
    /// Whether the Linux tasks carry their `needs:` tags.
    tagged: bool,
    /// Whether the cache holds each task with a script, in graph order.
    hits: [bool; 7],
}

impl IosCase {
    /// Returns the cache's answer for each task with a script.
    fn cache_answers(self) -> BTreeMap<TaskHash, CacheState> {
        let scripted =
            IOS_GRAPH.iter().filter(|task| task.kind != IosKind::Rollup);
        let answers = scripted.zip(self.hits).map(|(task, hit)| {
            let answer = if hit {
                CacheState::Hit
            } else {
                CacheState::Miss
            };
            (TaskHash::from(task.name), answer)
        });
        answers.collect()
    }

    /// Returns how many of the Mac tasks the cache misses.
    fn count_mac_misses(self) -> usize {
        let scripted =
            IOS_GRAPH.iter().filter(|task| task.kind != IosKind::Rollup);
        let answers = scripted.zip(self.hits);
        answers
            .filter(|(task, hit)| task.kind == IosKind::Mac && !hit)
            .count()
    }
}

/// Returns an unlimited pool that has the given capabilities.
fn host_pool(name: &str, has: &[&str], priority: i32) -> RunnerPool {
    RunnerPool {
        name: PoolName::from(name),
        group: JobGroup::from(name),
        has: has.iter().copied().map(CapName::from).collect(),
        priority: PoolPriority(priority),
        ..RunnerPool::plain_pool()
    }
}

/// Returns Nephew's setup capabilities, each of which takes ten seconds.
fn setup_capabilities() -> CapabilitySet {
    let names = ["next-cache", "xorriso", "xcode", "simulator", "wda"];
    let defined = names.iter().map(|name| {
        let setup = CapabilityKind::Setup(Duration::from_secs(10));
        (CapName::from(*name), setup)
    });
    CapabilitySet {
        defined: defined.collect(),
        ..CapabilitySet::default()
    }
}

impl From<IosCase> for PlanRequest {
    /// Builds Nephew's iOS graph with two Linux pools and a Mac pool.
    fn from(case: IosCase) -> Self {
        let tasks = IOS_GRAPH.iter().map(|task| {
            let key = TaskKey::from_str_parts(task.package, task.name);
            (key, task.to_turbo_task(case.tagged))
        });
        Self {
            tasks: TaskList::new(tasks.collect()).unwrap_or_default(),
            pools: vec![
                host_pool("linux-x64", &["linux", "x64"], 50),
                host_pool("linux-arm64", &["linux", "arm64"], 40),
                host_pool("mac", &["macos", "arm64"], 10),
            ],
            capabilities: setup_capabilities(),
            cache: case.cache_answers(),
            ..Self::default()
        }
    }
}

#[test]
fn linux_prerequisites_land_on_linux_and_the_mac_tasks_on_the_mac() {
    check!()
        .with_type::<IosCase>()
        .exhaustive()
        .for_each(|case| {
            let request = PlanRequest::from(*case);
            let plan = request.plan_shards().unwrap();
            let is_mac = |task: &PlannedTask| task.id.task.0.ends_with(":ios");
            plan.shards.iter().for_each(|shard| {
                let members: Vec<_> = plan.tasks_of(shard).collect();
                let macs = members.iter().copied().filter(|t| is_mac(t));
                let others = members.iter().copied().filter(|t| !is_mac(t));
                assert!(request.pool_fits(shard.pool, &members));
                assert!(macs.clone().count() == 0 || shard.pool == 2);
                assert!(macs.count() == 0 || others.count() == 0);
                let listed = shard.entry.tasks.len();
                assert!(
                    !case.tagged || shard.pool != 2 || listed == members.len()
                );
            });
            let planned = plan.tasks.iter().filter(|t| is_mac(t));
            assert_eq!(planned.count(), case.count_mac_misses());
        });
}

#[test]
fn a_task_inherits_only_from_prerequisites_that_share_its_host() {
    check!()
        .with_type::<IosCase>()
        .exhaustive()
        .for_each(|case| {
            let plan = PlanRequest::from(*case).plan_shards().unwrap();
            let foreign = ["linux", "x64", "xorriso", "next-cache"];
            let macs =
                plan.tasks.iter().filter(|t| t.id.task.0.ends_with(":ios"));
            macs.for_each(|task| {
                assert!(task.needs.iter().all(|need| {
                    !foreign.iter().any(|name| need == &CapName::from(*name))
                }));
            });
            let config =
                plan.tasks.iter().find(|t| t.id.task.0.ends_with("config"));
            if let Some(task) = config {
                let wants_x64 = case.tagged && !case.hits[1];
                let has_x64 = task.needs.contains(&CapName::from("x64"));
                assert_eq!(has_x64, wants_x64);
            }
        });
}
