//! Small constructors for the pieces of a request.

use std::collections::BTreeMap;

use crate::names::{
    EnvVar, JobGroup, PackageName, PoolName, TaskHash, TaskName,
};
use crate::request::overlay::EnvOverlay;
use crate::request::plan::PlanRequest;
use crate::rules::units::{SamePackage, UnitRules};
use crate::rules::weights::WeightRules;
use crate::runners::fleet::{FleetCensus, FreeRunners};
use crate::runners::pool::{
    FleetKind, OnFull, PoolCheckout, PoolPriority, RunnerCost, RunnerPool,
    RunsOn,
};
use crate::runners::profile::ShardProfile;
use crate::shards::template::ShardTemplate;
use crate::tasks::input::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskIndex,
    TaskKey, TaskList, TurboTask,
};
use std::time::Duration;

/// The tasks that another run runs, with their hashes.
pub(crate) type Runs = BTreeMap<TaskKey, TaskHash>;

impl TurboTask {
    /// Builds a scripted task with no hash, tags or environment.
    pub(crate) fn plain_task(
        deps: Vec<TaskIndex>,
        listing: ListingStatus,
    ) -> Self {
        Self {
            hash: None,
            hash_reason: None,
            deps,
            tags: Vec::new(),
            package_tags: Vec::new(),
            cacheable: CachePolicy::Cached,
            script: ScriptPresence::Present,
            listing,
            scope: AffectedScope::Affected,
            pass_through_env: Vec::new(),
            outputs: Vec::new(),
            parts: None,
        }
    }
}

impl RunnerPool {
    /// Builds an unlimited pool in group `g` with the default profile.
    pub(crate) fn plain_pool() -> Self {
        Self {
            name: PoolName::from("p"),
            group: JobGroup::from("g"),
            runs_on: RunsOn::Labels(Vec::new()),
            has: Vec::new(),
            refuses: Vec::new(),
            fleet: FleetKind::Unlimited,
            on_full: OnFull::Queue,
            priority: PoolPriority(0),
            cost: RunnerCost(1.0),
            shard: ShardProfile::default(),
            checkout: PoolCheckout::default(),
        }
    }
}

impl FleetCensus {
    /// Builds a fleet with nothing but these free runners online.
    pub(crate) fn with_free(free: FreeRunners) -> Self {
        Self {
            listed: Some(usize::from(free.0)),
            online: usize::from(free.0),
            free,
            ..Self::default()
        }
    }
}

impl TaskKey {
    /// Builds an id from its package and its task name.
    pub(crate) fn from_str_parts(package: &str, task: &str) -> Self {
        Self {
            package: PackageName::from(package),
            task: TaskName::from(task),
        }
    }
}

impl EnvOverlay {
    /// Builds an overlay that sets the variable `Z` and skips these tasks.
    pub(crate) fn setting_z(except: Vec<TaskKey>) -> Self {
        let set = BTreeMap::from([(
            EnvVar::from("Z"),
            ShardTemplate { parts: Vec::new() },
        )]);
        Self {
            except,
            set,
            ..Self::default()
        }
    }
}

impl PlanRequest {
    /// Builds a request with two listed tasks of different packages that share
    /// one prerequisite.
    pub(crate) fn sharing_a_prerequisite(
        weight: Duration,
        limit: Duration,
    ) -> Self {
        let key = |package: &str| TaskKey::from_str_parts(package, "t");
        let needing =
            || TurboTask::plain_task(vec![TaskIndex(2)], ListingStatus::Listed);
        let tasks = [
            (key("x"), needing()),
            (key("y"), needing()),
            (
                key("z"),
                TurboTask::plain_task(Vec::new(), ListingStatus::Unlisted),
            ),
        ];
        Self {
            tasks: TaskList::new(tasks.into()).unwrap_or_default(),
            pools: vec![RunnerPool::plain_pool()],
            weights: WeightRules {
                fallback: Vec::new(),
                default_seconds: weight,
            },
            units: UnitRules {
                same_package: SamePackage::Separate,
                shared_prerequisite_seconds: limit,
            },
            ..Self::default()
        }
    }
}
