//! Small constructors for the pieces of a request.

use std::collections::BTreeMap;

use crate::names::{
    EnvVar, JobGroup, PackageName, PoolName, TaskHash, TaskName,
};
use crate::overlay::Overlay;
use crate::pool::{Cost, Fleet, OnFull, Pool, Priority, RunsOn};
use crate::profile::ShardProfile;
use crate::request::PlanRequest;
use crate::task::{Cacheable, Listing, Scope, Script, Task, TaskKey};
use crate::template::Template;
use crate::time::Seconds;
use crate::unit_rules::{SamePackage, Units};
use crate::weights::Weights;

/// The tasks another run runs, with their hashes.
pub(in super::super) type Runs = BTreeMap<TaskKey, TaskHash>;

impl Task {
    /// A scripted task with no hash, tags or env.
    pub(in super::super) fn plain(
        deps: Vec<TaskKey>,
        listing: Listing,
    ) -> Self {
        Self {
            hash: None,
            hash_reason: None,
            deps,
            tags: Vec::new(),
            package_tags: Vec::new(),
            cacheable: Cacheable::Cached,
            script: Script::Present,
            listing,
            scope: Scope::Affected,
            pass_through_env: Vec::new(),
        }
    }
}

impl Pool {
    /// An unlimited pool in group `g` with the default profile.
    pub(in super::super) fn plain() -> Self {
        Self {
            name: PoolName::from("p"),
            group: JobGroup::from("g"),
            runs_on: RunsOn::Labels(Vec::new()),
            has: Vec::new(),
            refuses: Vec::new(),
            fleet: Fleet::Unlimited,
            on_full: OnFull::Queue,
            priority: Priority(0),
            cost: Cost(1.0),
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

impl Overlay {
    /// An overlay that sets the variable `Z`, and skips these tasks.
    pub(in super::super) fn setting_z(except: Vec<TaskKey>) -> Self {
        let set = BTreeMap::from([(
            EnvVar::from("Z"),
            Template { parts: Vec::new() },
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
        weight: Seconds,
        limit: Seconds,
    ) -> Self {
        let key = |package: &str| TaskKey::from_str_parts(package, "t");
        let prerequisite = key("z");
        let needing =
            || Task::plain(vec![prerequisite.clone()], Listing::Listed);
        let tasks = [
            (key("x"), needing()),
            (key("y"), needing()),
            (
                prerequisite.clone(),
                Task::plain(Vec::new(), Listing::Unlisted),
            ),
        ];
        Self {
            tasks: tasks.into_iter().collect(),
            pools: vec![Pool::plain()],
            weights: Weights {
                fallback: Vec::new(),
                default_seconds: weight,
            },
            units: Units {
                same_package: SamePackage::Separate,
                shared_prerequisite_seconds: limit,
            },
            ..Self::default()
        }
    }
}
