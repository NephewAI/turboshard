//! Runs of one-task units that the doc examples and the properties share.

use std::collections::BTreeMap;

use crate::duration::DurationSeconds;
use crate::free_fleet::FreeRunners;
use crate::names::{JobGroup, Label, PackageName, PoolName, TaskName};
use crate::plan_error::TaskCount;
use crate::plan_request::PlanRequest;
use crate::runner_pool::{
    FleetKind, OnFull, PoolPriority, RunnerCost, RunnerPool, RunsOn,
};
use crate::shard_profile::ShardProfile;
use crate::task::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskKey,
    TaskList, TurboTask,
};
use crate::task_tag::TaskTag;
use crate::weight_rules::WeightRules;

/// Requests whose tasks each take [`ExampleRuns::TASK_SECONDS`].
#[derive(Debug, Clone, Copy)]
pub struct ExampleRuns;

impl ExampleRuns {
    /// The planned seconds of every task.
    pub const TASK_SECONDS: DurationSeconds = DurationSeconds(100);

    /// A pool in group `linux` with the default shard profile.
    fn build_pool(name: &str, fleet: FleetKind, priority: i32) -> RunnerPool {
        RunnerPool {
            name: PoolName::from(name),
            group: JobGroup::from("linux"),
            runs_on: RunsOn::Labels(vec![Label::from(name)]),
            has: Vec::new(),
            refuses: Vec::new(),
            fleet,
            on_full: OnFull::Queue,
            priority: PoolPriority(priority),
            cost: RunnerCost(1.0),
            shard: ShardProfile::default(),
        }
    }

    /// `count` tasks named after `prefix`, each pinned to `pin` when given.
    fn build_tasks(
        prefix: &str,
        count: TaskCount,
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
                hash: None,
                hash_reason: None,
                deps: Vec::new(),
                tags: tags.iter().cloned().collect(),
                package_tags: Vec::new(),
                cacheable: CachePolicy::Cached,
                script: ScriptPresence::Present,
                listing: ListingStatus::Listed,
                scope: AffectedScope::Affected,
                pass_through_env: Vec::new(),
            };
            (key, task)
        })
    }

    /// A request for these pools and tasks, every task at the same weight.
    fn build_request(
        pools: Vec<RunnerPool>,
        tasks: BTreeMap<TaskKey, TurboTask>,
        free: &[(&str, FreeRunners)],
    ) -> PlanRequest {
        let weights = WeightRules {
            fallback: Vec::new(),
            default_seconds: Self::TASK_SECONDS,
        };
        let free = free.iter().map(|(pool, n)| (PoolName::from(*pool), *n));
        PlanRequest {
            tasks: TaskList::new(tasks.into_iter().collect())
                .unwrap_or_default(),
            pools,
            weights,
            free: free.collect(),
            ..PlanRequest::default()
        }
    }

    /// One pool with no limit, and this many tasks.
    ///
    /// # Examples
    ///
    /// ```
    /// // The runner count follows ADR 0228's table at concurrency 2:
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::TaskCount;
    ///
    /// for (tasks, runners) in [(15, 9), (30, 15), (50, 23), (90, 40usize)] {
    ///     let plan = ExampleRuns::overflow_only(TaskCount(tasks))
    ///         .plan_shards()
    ///         .unwrap();
    ///     assert_eq!(plan.shards.len(), runners);
    /// }
    /// ```
    ///
    /// ```
    /// // A max is a ceiling, not a target:
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::{PlanRequest, TaskCount};
    ///
    /// let wide = ExampleRuns::overflow_only(TaskCount(200));
    /// let max = Some("48".parse().unwrap());
    /// let capped = PlanRequest { max, ..wide.clone() };
    /// assert_eq!(capped.plan_shards().unwrap().shards.len(), 48);
    /// assert_eq!(wide.plan_shards().unwrap().shards.len(), 89);
    /// ```
    ///
    /// ```
    /// // With no max, GitHub's matrix limit holds and the plan warns:
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::{PlanNote, TaskCount};
    ///
    /// let run = ExampleRuns::overflow_only(TaskCount(700));
    /// let plan = run.plan_shards().unwrap();
    /// assert_eq!(plan.shards.len(), 256);
    /// let first = plan.notes.first();
    /// assert!(matches!(first, Some(PlanNote::MatrixFull { .. })));
    /// ```
    #[must_use]
    pub fn overflow_only(count: TaskCount) -> PlanRequest {
        let pool = Self::build_pool("ubuntu", FleetKind::Unlimited, 0);
        let tasks = Self::build_tasks("p", count, None);
        Self::build_request(vec![pool], tasks.collect(), &[])
    }

    /// nephew's pools: trx, a fixed fleet with some free, then `StarSling`.
    ///
    /// # Examples
    ///
    /// ```
    /// // nephew's sample run, 2,000 planned seconds, trx full, gets 11:
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::{FreeRunners, PlanRequest, PoolName};
    /// use turboshard_plan::{RunnerCount, TaskCount};
    ///
    /// let run = ExampleRuns::build_nephew_run(TaskCount(20), FreeRunners(0));
    /// let run = PlanRequest { max: Some("48".parse().unwrap()), ..run };
    /// let plan = run.plan_shards().unwrap();
    /// let starsling = PoolName::from("starsling");
    /// assert_eq!(plan.runners_on(&starsling), RunnerCount(11));
    /// ```
    ///
    /// trx's free runners go first, and `StarSling` takes the rest:
    ///
    /// ```
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::{FreeRunners, PlanRequest, PoolName};
    /// use turboshard_plan::{RunnerCount, TaskCount};
    ///
    /// let run = ExampleRuns::build_nephew_run(TaskCount(90), FreeRunners(2));
    /// let run = PlanRequest { max: Some("48".parse().unwrap()), ..run };
    /// let plan = run.plan_shards().unwrap();
    /// assert_eq!(plan.runners_on(&PoolName::from("trx")), RunnerCount(2));
    /// let starsling = PoolName::from("starsling");
    /// assert_eq!(plan.runners_on(&starsling), RunnerCount(38));
    /// ```
    #[must_use]
    pub fn build_nephew_run(
        count: TaskCount,
        trx_free: FreeRunners,
    ) -> PlanRequest {
        let trx = Self::build_pool("trx", FleetKind::Fixed, 100);
        let starsling = Self::build_pool("starsling", FleetKind::Unlimited, 50);
        let tasks = Self::build_tasks("p", count, None);
        let free = [("trx", trx_free)];
        Self::build_request(vec![trx, starsling], tasks.collect(), &free)
    }

    /// A big class pinned to a box, and a small one to a trx, each with free.
    ///
    /// # Examples
    ///
    /// ```
    /// // A big class can't starve a small one: each gets a runner first.
    /// use turboshard_plan::examples::ExampleRuns;
    /// use turboshard_plan::{FreeRunners, PoolName, RunnerCount, TaskCount};
    ///
    /// let run = ExampleRuns::big_and_small(
    ///     TaskCount(6),
    ///     TaskCount(1),
    ///     (FreeRunners(3), FreeRunners(0)),
    /// );
    /// let plan = run.plan_shards().unwrap();
    /// assert_eq!(plan.runners_on(&PoolName::from("box")), RunnerCount(3));
    /// assert_eq!(plan.runners_on(&PoolName::from("trx")), RunnerCount(1));
    /// ```
    #[must_use]
    pub fn big_and_small(
        big: TaskCount,
        small: TaskCount,
        free: (FreeRunners, FreeRunners),
    ) -> PlanRequest {
        let boxed = Self::build_pool("box", FleetKind::Fixed, 100);
        let trx = Self::build_pool("trx", FleetKind::Fixed, 90);
        let tasks = Self::build_tasks("b", big, Some("box"))
            .chain(Self::build_tasks("s", small, Some("trx")));
        let free = [("box", free.0), ("trx", free.1)];
        Self::build_request(vec![boxed, trx], tasks.collect(), &free)
    }
}

#[cfg(test)]
mod tests;
