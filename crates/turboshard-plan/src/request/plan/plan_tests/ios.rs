//! Property test over Nephew's iOS tasks, which span a Linux and a Mac pool.

use bolero::check;
use bolero_generator::TypeGenerator;

use super::*;
use crate::shards::plan::PlannedTask;

/// What a task of Nephew's iOS graph is.
#[derive(Clone, Copy)]
enum IosKind {
    /// A task that runs anywhere.
    Plain,
    /// A task that runs on the Mac.
    Mac,
    /// A task that stages the Mac's inputs, which only Linux can do.
    Stage,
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
}

impl IosTask {
    /// Returns the planner's task, tagged as Nephew would tag it.
    fn to_turbo_task(&self, tagged: bool) -> TurboTask {
        let needs = |name: &str| TaskTag::Needs(CapName::from(name));
        let tags = match self.kind {
            IosKind::Mac => vec![needs("macos")],
            IosKind::Stage if tagged => vec![needs("linux")],
            _ => Vec::new(),
        };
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

/// Nephew's iOS tasks in id order, from `apps/phone/turbo.json`.
const IOS_GRAPH: [IosTask; 7] = [
    IosTask {
        package: "@nephew/app",
        name: "build:phone-web",
        deps: &[],
        kind: IosKind::Plain,
    },
    IosTask {
        package: "@nephew/phone",
        name: "build:ios",
        deps: &[5],
        kind: IosKind::Mac,
    },
    IosTask {
        package: "@nephew/phone",
        name: "check:phone",
        deps: &[1, 6],
        kind: IosKind::Rollup,
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:config",
        deps: &[0, 5],
        kind: IosKind::Stage,
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:flows",
        deps: &[],
        kind: IosKind::Stage,
    },
    IosTask {
        package: "@nephew/phone",
        name: "stage:ios:native",
        deps: &[],
        kind: IosKind::Stage,
    },
    IosTask {
        package: "@nephew/phone",
        name: "test:ios",
        deps: &[1],
        kind: IosKind::Mac,
    },
];

/// Whether the stage tasks say they need Linux, and which of them the cache
/// already holds.
#[derive(Debug, Clone, Copy, TypeGenerator)]
struct IosCase {
    /// Whether the stage tasks carry `needs:linux`.
    tagged: bool,
    /// Whether the cache holds the config, flows and native stage tasks.
    hits: [bool; 3],
}

impl IosCase {
    /// Returns the cache's answer for each stage task.
    fn cache_answers(self) -> BTreeMap<TaskHash, CacheState> {
        let stages =
            ["stage:ios:config", "stage:ios:flows", "stage:ios:native"];
        let answers = stages.iter().zip(self.hits).map(|(name, hit)| {
            let answer = if hit {
                CacheState::Hit
            } else {
                CacheState::Miss
            };
            (TaskHash::from(*name), answer)
        });
        answers.collect()
    }
}

/// Returns an unlimited pool that has one host capability.
fn single_host_pool(name: &str, has: &str, priority: i32) -> RunnerPool {
    RunnerPool {
        name: PoolName::from(name),
        group: JobGroup::from(name),
        has: vec![CapName::from(has)],
        priority: PoolPriority(priority),
        ..RunnerPool::plain_pool()
    }
}

impl From<IosCase> for PlanRequest {
    /// Builds Nephew's iOS graph with a Linux pool and a Mac pool.
    fn from(case: IosCase) -> Self {
        let tasks = IOS_GRAPH.iter().map(|task| {
            let key = TaskKey::from_str_parts(task.package, task.name);
            (key, task.to_turbo_task(case.tagged))
        });
        Self {
            tasks: TaskList::new(tasks.collect()).unwrap_or_default(),
            pools: vec![
                single_host_pool("linux", "linux", 50),
                single_host_pool("mac", "macos", 10),
            ],
            cache: case.cache_answers(),
            ..Self::default()
        }
    }
}

#[test]
fn staging_lands_on_linux_and_the_mac_tasks_on_the_mac() {
    check!()
        .with_type::<IosCase>()
        .exhaustive()
        .for_each(|case| {
            let request = PlanRequest::from(*case);
            let plan = request.plan_shards().unwrap();
            let is_mac = |task: &PlannedTask| task.id.task.0.ends_with(":ios");
            let is_stage =
                |task: &PlannedTask| task.id.task.0.starts_with("stage:");
            plan.shards.iter().for_each(|shard| {
                let members: Vec<_> = plan.tasks_of(shard).collect();
                let macs = members.iter().copied().filter(|t| is_mac(t));
                let stages = members.iter().copied().filter(|t| is_stage(t));
                let (macs, stages) = (macs.count(), stages.count());
                assert!(request.pool_fits(shard.pool, &members));
                assert!(macs == 0 || shard.pool == 1);
                assert!(!case.tagged || stages == 0 || shard.pool == 0);
                assert!(macs == 0 || stages == 0);
            });
            assert_eq!(plan.tasks.iter().filter(|t| is_mac(t)).count(), 2);
        });
}
