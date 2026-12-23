//! Requests of one-task units that the property tests share.

use std::collections::BTreeMap;
use std::time::Duration;

use crate::names::{JobGroup, Label, PackageName, PoolName, TaskName};
use crate::request::plan::PlanRequest;
use crate::rules::weights::WeightRules;
use crate::runners::count::RunnerCount;
use crate::runners::fleet::{FleetCensus, FreeRunners};
use crate::runners::max::{MATRIX_LIMIT, MaxRunners};
use crate::runners::pool::{FleetKind, PoolPriority, RunnerPool, RunsOn};
use crate::runners::profile::ShardProfile;
use crate::shards::plan::ReportCount;
use crate::tasks::input::{ListingStatus, TaskKey, TaskList, TurboTask};
use crate::tasks::tag::TaskTag;

/// Returns the runners that the formula wants for tasks that each take this
/// long, or the fewer whose places the tasks fill.
pub(crate) fn formula_runners(
    tasks: ReportCount,
    each: Duration,
    shard: ShardProfile,
) -> RunnerCount {
    let places = u32::from(u8::from(shard.concurrency));
    let filled = u16::try_from(tasks.0.div_ceil(places)).unwrap_or(u16::MAX);
    RunnerCount::from_formula(each.saturating_mul(tasks.0), &shard)
        .min(RunnerCount(filled.max(1)))
}

/// Returns the formula's runners for the default concurrency, within the cap.
pub(crate) fn capped_runners(
    tasks: ReportCount,
    cap: Option<MaxRunners>,
) -> usize {
    let each = TASK_SECONDS;
    let wanted = formula_runners(tasks, each, ShardProfile::default());
    let ceiling = u16::from(cap.unwrap_or(MATRIX_LIMIT));
    usize::from(wanted.0.min(ceiling))
}

/// The planned seconds of every example task.
pub(crate) const TASK_SECONDS: Duration = Duration::from_secs(100);

/// A pool in group `linux` with the default shard profile.
fn build_example_pool(
    name: &str,
    fleet: FleetKind,
    priority: i32,
) -> RunnerPool {
    RunnerPool {
        name: PoolName::from(name),
        group: JobGroup::from("linux"),
        runs_on: RunsOn::Labels(vec![Label::from(name)]),
        fleet,
        priority: PoolPriority(priority),
        ..RunnerPool::plain_pool()
    }
}

/// Builds `count` tasks named after `prefix`, each pinned to `pin` when given.
fn build_example_tasks(
    prefix: &str,
    count: ReportCount,
    pin: Option<&str>,
) -> impl Iterator<Item = (TaskKey, TurboTask)> {
    let tags = pin.map(|pool| TaskTag::Pool(PoolName::from(pool)));
    let prefix = prefix.to_owned();
    (0..count.0).map(move |at| {
        let key = TaskKey {
            package: PackageName(format!("{prefix}{at:05}")),
            task: TaskName::from("t"),
        };
        let task = TurboTask {
            tags: tags.iter().cloned().collect(),
            ..TurboTask::plain_task(Vec::new(), ListingStatus::Listed)
        };
        (key, task)
    })
}

/// Builds a request for these pools and tasks, with every task at the same
/// weight.
fn build_example_request(
    pools: Vec<RunnerPool>,
    tasks: BTreeMap<TaskKey, TurboTask>,
    free: &[(&str, FreeRunners)],
) -> PlanRequest {
    let weights = WeightRules {
        fallback: Vec::new(),
        default_seconds: TASK_SECONDS,
    };
    let fleets = free.iter().map(|(pool, free)| {
        (PoolName::from(*pool), FleetCensus::with_free(*free))
    });
    PlanRequest {
        tasks: TaskList::new(tasks.into_iter().collect()).unwrap_or_default(),
        pools,
        weights,
        fleets: fleets.collect(),
        ..PlanRequest::default()
    }
}

impl PlanRequest {
    /// Builds one pool with no limit and this many tasks.
    pub(crate) fn from_unlimited_pool(count: ReportCount) -> PlanRequest {
        let pool = build_example_pool("ubuntu", FleetKind::Unlimited, 0);
        let tasks = build_example_tasks("p", count, None);
        build_example_request(vec![pool], tasks.collect(), &[])
    }

    /// Builds the nephew pools: trx as a fixed fleet with some free runners,
    /// then `StarSling`.
    pub(crate) fn from_nephew_pools(
        count: ReportCount,
        trx_free: FreeRunners,
    ) -> PlanRequest {
        let trx = build_example_pool("trx", FleetKind::Fixed, 100);
        let starsling =
            build_example_pool("starsling", FleetKind::Unlimited, 50);
        let tasks = build_example_tasks("p", count, None);
        let free = [("trx", trx_free)];
        build_example_request(vec![trx, starsling], tasks.collect(), &free)
    }

    /// Builds a class pinned to `StarSling` and one that may also run on a trx
    /// with some free runners.
    pub(crate) fn from_shared_pool(
        pinned: ReportCount,
        loose: ReportCount,
        trx_free: FreeRunners,
    ) -> PlanRequest {
        let trx = build_example_pool("trx", FleetKind::Fixed, 100);
        let starsling =
            build_example_pool("starsling", FleetKind::Unlimited, 50);
        let tasks = build_example_tasks("s", pinned, Some("starsling"))
            .chain(build_example_tasks("p", loose, None));
        let free = [("trx", trx_free)];
        build_example_request(vec![trx, starsling], tasks.collect(), &free)
    }

    /// Builds a big class pinned to a box and a small class pinned to a trx,
    /// each with free runners.
    pub(crate) fn from_pinned_classes(
        big: ReportCount,
        small: ReportCount,
        free: (FreeRunners, FreeRunners),
    ) -> PlanRequest {
        let boxed = build_example_pool("box", FleetKind::Fixed, 100);
        let trx = build_example_pool("trx", FleetKind::Fixed, 90);
        let tasks = build_example_tasks("b", big, Some("box"))
            .chain(build_example_tasks("s", small, Some("trx")));
        let free = [("box", free.0), ("trx", free.1)];
        build_example_request(vec![boxed, trx], tasks.collect(), &free)
    }
}
