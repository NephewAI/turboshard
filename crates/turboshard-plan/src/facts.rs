//! The rules' input facts, read off a prepared request.

use std::collections::{BTreeMap, BTreeSet};

use crate::names::PackageName;
use crate::prepared::Prepared;
use crate::rules::{CapIx, Facts, PackageIx, PoolIx, TaskIx, Weighed};
use crate::tag::Tag;
use crate::task::Script;
use crate::time::Milliseconds;

impl Facts {
    /// The facts for the kept tasks of a prepared request.
    pub(crate) fn of(prepared: &Prepared<'_>, kept: &[usize]) -> Self {
        let mut facts = Self {
            tasks: kept.iter().map(|at| TaskIx(*at)).collect(),
            ..Self::default()
        };
        let mut packages: BTreeMap<&PackageName, PackageIx> = BTreeMap::new();
        for (at, node) in prepared.graph.nodes.iter().enumerate() {
            let task = TaskIx(at);
            facts.add_tags(prepared, task, node.task.all_tags());
            let next = PackageIx(packages.len());
            let package = *packages.entry(&node.id.package).or_insert(next);
            facts.packages.push((task, package));
            let missed = node.deps.iter().filter(|dep| {
                prepared.graph.node(**dep).is_some_and(|dep| dep.missed)
            });
            facts.missed.extend(missed.map(|dep| (task, TaskIx(*dep))));
            if node.task.script == Script::Present {
                facts.weights.push((task, Weighed(node.weight.duration.0)));
            }
        }
        facts.add_reach(prepared, kept);
        let limit = Milliseconds::from(
            prepared.request.units.shared_prerequisite_seconds,
        );
        facts.threshold = Some(Weighed(limit.0)).filter(|limit| limit.0 > 0);
        facts.add_pools(prepared);
        facts
    }

    /// The capabilities and pools a task's tags name.
    fn add_tags<'t>(
        &mut self,
        prepared: &Prepared<'_>,
        task: TaskIx,
        tags: impl Iterator<Item = &'t Tag>,
    ) {
        for tag in tags {
            match tag {
                Tag::Needs(name) => {
                    self.tagged.extend(
                        prepared.cap_index(name).map(|cap| (task, CapIx(cap))),
                    );
                }
                Tag::Pool(name) => {
                    self.pinned.extend(
                        prepared
                            .pool_index(name)
                            .map(|pool| (task, PoolIx(pool))),
                    );
                }
                Tag::Env(_) | Tag::Other(_) => {}
            }
        }
    }

    /// Each kept task with the kept tasks it reaches through missed ones.
    fn add_reach(&mut self, prepared: &Prepared<'_>, kept: &[usize]) {
        let stay: BTreeSet<&usize> = kept.iter().collect();
        for at in kept {
            let reach = prepared.graph.missed_prerequisites(*at);
            let planned = reach.iter().filter(|dep| stay.contains(dep));
            self.planned
                .extend(planned.map(|dep| (TaskIx(*at), TaskIx(*dep))));
        }
    }

    /// Hosts, pools, and what each pool has and refuses.
    fn add_pools(&mut self, prepared: &Prepared<'_>) {
        let hosts = prepared.names.iter().enumerate();
        self.hosts = hosts
            .filter(|(_, name)| prepared.is_host(name))
            .map(|(at, _)| CapIx(at))
            .collect();
        for (at, pool) in prepared.request.pools.iter().enumerate() {
            self.pools.push(PoolIx(at));
            let has =
                pool.has.iter().filter_map(|name| prepared.cap_index(name));
            self.has.extend(has.map(|cap| (PoolIx(at), CapIx(cap))));
            let refuses = pool
                .refuses
                .iter()
                .filter_map(|name| prepared.cap_index(name));
            self.refuses
                .extend(refuses.map(|cap| (PoolIx(at), CapIx(cap))));
        }
    }
}
