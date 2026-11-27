//! Helpers the whole-plan properties share.

use std::collections::{BTreeMap, BTreeSet};

use super::*;
use crate::context::TemplateContext;
use crate::names::{EnvVar, Rendered, VarValue};
use crate::names::{JobGroup, PackageName, TaskName};
use crate::overlay::Overlay;
use crate::plan::{Plan, PlannedTask};
use crate::pool::Pool;
use crate::pool::{Cost, Fleet, OnFull, Priority, RunsOn};
use crate::profile::ShardProfile;
use crate::shard::Shard;
use crate::tag::Tag;
use crate::task::Task;
use crate::task::{Cacheable, Listing, Scope, Script};
use crate::unit_rules::{SamePackage, Units};
use crate::weights::Weights;

/// The tasks another run runs, with their hashes.
pub(super) type Runs = BTreeMap<TaskKey, TaskHash>;
use crate::template::{Condition, Template, Var};
use crate::time::Seconds;

impl PlanRequest {
    /// The request with every name its tags and templates use defined.
    pub(super) fn repaired(mut self) -> Self {
        let tags: Vec<Tag> = self
            .tasks
            .values()
            .flat_map(|task| task.all_tags().cloned())
            .collect();
        for tag in &tags {
            match tag {
                Tag::Needs(name) => {
                    let kind = if name.0 == "a" {
                        CapabilityKind::Host
                    } else {
                        CapabilityKind::Setup(Seconds(5))
                    };
                    self.capabilities
                        .defined
                        .entry(name.clone())
                        .or_insert(kind);
                }
                Tag::Pool(name) => self.define_pool(name),
                Tag::Env(name) => {
                    self.overlays.entry(name.clone()).or_default();
                }
                Tag::Other(_) => {}
            }
        }
        self.pass_overlay_variables_through();
        self.define_variables();
        self
    }

    /// Adds a pool of this name, a copy of the first.
    fn define_pool(&mut self, name: &PoolName) {
        let missing = self.pools.iter().all(|pool| pool.name != *name);
        let first = self.pools.first().cloned().filter(|_| missing);
        if let Some(first) = first {
            self.pools.push(Pool {
                name: name.clone(),
                ..first
            });
        }
    }

    /// Lets every task pass through what its overlays set.
    fn pass_overlay_variables_through(&mut self) {
        let overlays = self.overlays.clone();
        for (id, task) in &mut self.tasks {
            let names: Vec<OverlayName> = task
                .all_tags()
                .filter_map(|tag| match tag {
                    Tag::Env(name) => Some(name.clone()),
                    _ => None,
                })
                .collect();
            for overlay in names.iter().filter_map(|name| overlays.get(name)) {
                if !overlay.except.contains(id) {
                    task.pass_through_env.extend(overlay.set.keys().cloned());
                }
            }
        }
    }

    /// Gives every user variable a template names a value.
    fn define_variables(&mut self) {
        let overlays = self.overlays.values();
        let from_overlays = overlays.flat_map(|overlay: &Overlay| {
            overlay.when.iter().chain(overlay.set.values())
        });
        let labels = self.pools.iter().filter_map(|pool| match &pool.runs_on {
            RunsOn::Label(template) => Some(template),
            _ => None,
        });
        let named: BTreeSet<TemplateVariable> = self
            .env
            .values()
            .chain(from_overlays)
            .chain(labels)
            .flat_map(Template::variables)
            .filter_map(|var| match var {
                Var::User(name) => Some(name.clone()),
                _ => None,
            })
            .collect();
        for name in named {
            self.vars.entry(name).or_insert(VarValue::from("x"));
        }
    }

    /// The tasks planning reaches: listed, scripted, or through scriptless ones.
    pub(super) fn planned_ids(&self) -> BTreeSet<TaskKey> {
        let mut stack: Vec<&TaskKey> = self
            .tasks
            .iter()
            .filter(|(_, task)| task.listing == Listing::Listed)
            .map(|(id, _)| id)
            .collect();
        let mut seen = BTreeSet::new();
        let mut planned = BTreeSet::new();
        while let Some(id) = stack.pop() {
            let Some(task) = self.tasks.get(id) else {
                continue;
            };
            if !seen.insert(id) {
                continue;
            }
            match task.script {
                Script::Present => {
                    planned.insert(id.clone());
                }
                Script::Absent => stack.extend(&task.deps),
            }
        }
        planned
    }
}

impl PlanRequest {
    /// The repaired request and its plan, when it plans.
    pub(super) fn solved(&self) -> Option<(Self, Plan)> {
        let repaired = self.clone().repaired();
        let plan = repaired.plan().ok()?;
        Some((repaired, plan))
    }

    /// The pool a shard runs on.
    pub(super) fn pool_of(&self, shard: &Shard) -> Option<&Pool> {
        self.pools.get(shard.pool.0)
    }

    /// The templates' context for a shard.
    pub(super) fn context_of<'a>(
        &'a self,
        shard: &'a Shard,
    ) -> Option<TemplateContext<'a>> {
        let pool = self.pool_of(shard)?;
        Some(TemplateContext {
            run: &self.run,
            vars: &self.vars,
            group: &shard.entry.group,
            pool: &pool.name,
            index: shard.entry.index,
            profile: &pool.shard,
        })
    }

    /// The capabilities a task needs by its own tags and its dependencies', through any graph.
    pub(super) fn tagged_needs(&self, id: &TaskKey) -> BTreeSet<CapName> {
        let mut seen = BTreeSet::new();
        let mut stack = vec![id];
        let mut needs = BTreeSet::new();
        while let Some(at) = stack.pop() {
            let Some(task) = self.tasks.get(at) else {
                continue;
            };
            if !seen.insert(at) {
                continue;
            }
            for tag in task.all_tags() {
                if let Tag::Needs(name) = tag {
                    needs.insert(name.clone());
                }
            }
            stack.extend(&task.deps);
        }
        needs
    }
}

impl PlanRequest {
    /// The environment a task gets from its overlays in a shard, worked out from the config alone.
    pub(super) fn expected_env(
        &self,
        id: &TaskKey,
        ctx: &TemplateContext<'_>,
    ) -> BTreeMap<EnvVar, Rendered> {
        let mut env = BTreeMap::new();
        let tags = self.tasks.get(id).into_iter().flat_map(Task::all_tags);
        let overlays = tags.filter_map(|tag| match tag {
            Tag::Env(name) => self.overlays.get(name),
            _ => None,
        });
        for overlay in overlays.filter(|overlay| !overlay.except.contains(id)) {
            let when = overlay.when.as_ref();
            let applies = when.is_none_or(|when| {
                when.render(ctx)
                    .is_ok_and(|text| text.condition() == Condition::Applies)
            });
            if applies {
                let set = overlay.set.iter();
                env.extend(set.filter_map(|(var, template)| {
                    Some((var.clone(), template.render(ctx).ok()?))
                }));
            }
        }
        env
    }
}

impl Plan {
    /// The planned tasks of one shard.
    pub(super) fn tasks_of<'a>(
        &'a self,
        shard: &'a Shard,
    ) -> impl Iterator<Item = &'a PlannedTask> {
        self.tasks
            .iter()
            .filter(|task| shard.planned.contains(&task.id))
    }
}

impl PlanRequest {
    /// The request with one selection rule, no force, sampling or deferral.
    pub(super) fn selecting(&self, run: SelectRun, rule: Uncacheable) -> Self {
        let selection = Selection {
            run,
            uncacheable: rule,
        };
        let defer_to = None;
        Self {
            selection,
            force: Force::Off,
            sample: Sample(0),
            defer_to,
            ..self.clone()
        }
    }

    /// The task with this id.
    pub(super) fn task(&self, id: &TaskKey) -> Option<&Task> {
        self.tasks.get(id)
    }

    /// The pins a task's tags name.
    pub(super) fn pins_of(&self, id: &TaskKey) -> Vec<&PoolName> {
        let tags = self.task(id).into_iter().flat_map(Task::all_tags);
        tags.filter_map(|tag| match tag {
            Tag::Pool(name) => Some(name),
            _ => None,
        })
        .collect()
    }

    /// The capabilities a task needs by its own tags.
    pub(super) fn own_needs(&self, id: &TaskKey) -> BTreeSet<CapName> {
        let tags = self.task(id).into_iter().flat_map(Task::all_tags);
        tags.filter_map(|tag| match tag {
            Tag::Needs(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
    }

    /// Whether a capability is a host.
    pub(super) fn is_host(&self, name: &CapName) -> bool {
        self.capabilities.kind(name) == Some(CapabilityKind::Host)
    }

    /// The host needs among a planned task's needs.
    pub(super) fn host_needs(&self, task: &PlannedTask) -> BTreeSet<CapName> {
        task.needs
            .iter()
            .filter(|name| self.is_host(name))
            .cloned()
            .collect()
    }
}

impl Plan {
    /// The ids of the planned tasks.
    pub(super) fn kept(&self) -> BTreeSet<&TaskKey> {
        self.tasks.iter().map(|task| &task.id).collect()
    }

    /// The ids of the tasks the shards list as planned.
    pub(super) fn placed(&self) -> Vec<&TaskKey> {
        self.shards
            .iter()
            .flat_map(|shard| &shard.planned)
            .collect()
    }

    /// The planned tasks in the plan, by id.
    pub(super) fn planned(&self, id: &TaskKey) -> Option<&PlannedTask> {
        self.tasks.iter().find(|task| task.id == *id)
    }

    /// The shards of a group.
    pub(super) fn group(&self, group: &JobGroup) -> Vec<&Shard> {
        self.shards
            .iter()
            .filter(|shard| shard.entry.group == *group)
            .collect()
    }

    /// Whether a shard's matrix entry lists a hash.
    pub(super) fn lists_hashes(shards: &[&Shard]) -> bool {
        let tasks = shards.iter().flat_map(|shard| shard.entry.tasks.values());
        tasks.into_iter().any(|task| task.hash.is_some())
    }
}

impl PlanRequest {
    /// A copy that defers to a run holding the plan's tasks that `picks` choose.
    pub(super) fn deferring(
        &self,
        before: &Plan,
        picks: &[bool],
    ) -> (Self, Runs) {
        let chosen = before.tasks.iter().zip(picks.iter().cycle());
        let runs: Runs = chosen
            .filter(|(_, picked)| **picked)
            .filter_map(|(task, _)| Some((task.id.clone(), task.hash.clone()?)))
            .collect();
        let defer_to = Some(OtherPlan { runs: runs.clone() });
        (
            Self {
                defer_to,
                ..self.clone()
            },
            runs,
        )
    }
}

impl PlanRequest {
    /// The request without `defer-to`.
    pub(super) fn standalone(&self) -> Self {
        Self {
            defer_to: None,
            ..self.clone()
        }
    }
}

impl Plan {
    /// The ids of the tasks the left shards plan.
    pub(super) fn rescued(&self) -> BTreeSet<&TaskKey> {
        self.left.iter().flat_map(|shard| &shard.planned).collect()
    }
}

impl Task {
    /// A scripted task with no hash, tags or env.
    pub(super) fn plain(deps: Vec<TaskKey>, listing: Listing) -> Self {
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
    pub(super) fn plain() -> Self {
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

impl PlanRequest {
    /// Two listed tasks in different packages that both depend on one prerequisite.
    pub(super) fn sharing_a_prerequisite(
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

    /// The request with every default weight at this many seconds, and no recordings or max.
    pub(super) fn weighed_at(&self, seconds: Seconds) -> Self {
        let weights = Weights {
            fallback: Vec::new(),
            default_seconds: seconds,
        };
        Self {
            weights,
            durations: BTreeMap::new(),
            max: None,
            ..self.clone()
        }
    }

    /// The request with a task of one `env:` tag, and no overlay by that name.
    pub(super) fn tagged_env(
        &self,
        id: &TaskKey,
        task: &Task,
        overlay: &OverlayName,
    ) -> Self {
        let tags = vec![Tag::Env(overlay.clone())];
        let task = Task {
            tags,
            package_tags: Vec::new(),
            pass_through_env: Vec::new(),
            ..task.clone()
        };
        let mut request = self.clone();
        request.tasks.insert(id.clone(), task);
        request.overlays.remove(overlay);
        request
    }

    /// The request with an overlay of this name.
    pub(super) fn with_overlay(
        &self,
        name: &OverlayName,
        overlay: Overlay,
    ) -> Self {
        let mut request = self.clone();
        request.overlays.insert(name.clone(), overlay);
        request
    }
}

impl TaskKey {
    /// An id from its two parts.
    pub(super) fn from_str_parts(package: &str, task: &str) -> Self {
        Self {
            package: PackageName::from(package),
            task: TaskName::from(task),
        }
    }
}

impl Overlay {
    /// An overlay that sets the variable `Z`, and skips these tasks.
    pub(super) fn setting_z(except: Vec<TaskKey>) -> Self {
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
