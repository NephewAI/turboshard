//! Small constructors for the pieces of a request.

use std::collections::BTreeMap;

use crate::names::{
    EnvVar, JobGroup, PackageName, PoolName, TaskHash, TaskName,
};
use crate::overlay::EnvOverlay;
use crate::pool::{
    FleetKind, OnFull, PoolPriority, RunnerCost, RunnerPool, RunsOn,
};
use crate::profile::ShardProfile;
use crate::request::PlanRequest;
use crate::task::{
    AffectedScope, CachePolicy, ListingStatus, ScriptPresence, TaskKey,
    TurboTask,
};
use crate::template::ShardTemplate;
use crate::time::DurationSeconds;
use crate::unit_rules::{SamePackage, UnitRules};
use crate::weights::WeightRules;

/// The tasks another run runs, with their hashes.
pub(in super::super) type Runs = BTreeMap<TaskKey, TaskHash>;

impl TurboTask {
    /// A scripted task with no hash, tags or env.
    pub(in super::super) fn plain_task(
        deps: Vec<TaskKey>,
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
        }
    }
}

impl RunnerPool {
    /// An unlimited pool in group `g` with the default profile.
    pub(in super::super) fn plain_pool() -> Self {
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
        }
    }
}

impl TaskKey {
    /// An id from its two parts.
    pub(in super::super) fn from_str_parts(package: &str, task: &str) -> Self {
        Self {
            package: PackageName::from(package),
            task: TaskName::from(task),
        }
    }
}

impl EnvOverlay {
    /// An overlay that sets the variable `Z`, and skips these tasks.
    pub(in super::super) fn setting_z(except: Vec<TaskKey>) -> Self {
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
    /// Two listed tasks of different packages that share one prerequisite.
    pub(in super::super) fn sharing_a_prerequisite(
        weight: DurationSeconds,
        limit: DurationSeconds,
    ) -> Self {
        let key = |package: &str| TaskKey::from_str_parts(package, "t");
        let prerequisite = key("z");
        let needing = || {
            TurboTask::plain_task(
                vec![prerequisite.clone()],
                ListingStatus::Listed,
            )
        };
        let tasks = [
            (key("x"), needing()),
            (key("y"), needing()),
            (
                prerequisite.clone(),
                TurboTask::plain_task(Vec::new(), ListingStatus::Unlisted),
            ),
        ];
        Self {
            tasks: tasks.into_iter().collect(),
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
