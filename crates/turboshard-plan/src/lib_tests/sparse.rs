//! Property tests for the sparse-checkout sets that a whole plan gives its
//! shards.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::{TypeGenerator, produce};

use crate::names::{PackageName, TaskHash};
use crate::request::cache::CacheState;
use crate::request::plan::PlanRequest;
use crate::request::sparse::{SparseCheckout, WorkspaceLayout};
use crate::runners::pool::PoolCheckout;
use crate::shards::context::RunAttempt;
use crate::shards::count::ShardCount;
use crate::shards::matrix::MatrixEntry;
use crate::shards::matrix::{PlanLocation, PlanStep, PlanStore};
use crate::shards::plan::{LeftOutput, OutputBytes, ReportCount};
use crate::tasks::input::{TaskIndex, TurboTask};

/// A generated request of one task per package, where packages depend on later
/// packages and tasks wait for later tasks, with sparse rules that may be off.
#[derive(Debug, Clone, TypeGenerator)]
struct SparseCase {
    #[generator(1u8..=10)]
    packages: u8,
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    package_edges: Vec<(u8, u8)>,
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    task_edges: Vec<(u8, u8)>,
    rules: Option<SparseCheckout>,
    checkout: PoolCheckout,
    shards: ShardCount,
}

/// Returns the position that a task's package name stands for.
fn read_position(package: &PackageName) -> usize {
    package
        .0
        .trim_start_matches('p')
        .parse()
        .unwrap_or_default()
}

/// Returns the name of the package at a position.
fn name_package(at: usize) -> PackageName {
    PackageName(format!("p{at:05}"))
}

impl SparseCase {
    /// Returns the edges as positions, each pointing from a lower position to a
    /// higher one, and drops those that would not.
    fn order_edges(&self, edges: &[(u8, u8)]) -> BTreeSet<(usize, usize)> {
        let count = usize::from(self.packages);
        let ordered = edges.iter().filter_map(|(from, to)| {
            let from = usize::from(*from).checked_rem(count)?;
            let to = usize::from(*to).checked_rem(count)?;
            (from != to).then(|| (from.min(to), from.max(to)))
        });
        ordered.collect()
    }

    /// Gives each task its waits, and a cached hash to the tasks waited for, so
    /// that they do not run in the shard of the tasks that wait for them.
    fn build_tasks(&self, request: &mut PlanRequest) {
        let edges = self.order_edges(&self.task_edges);
        let waited_for: BTreeSet<usize> =
            edges.iter().map(|(_, to)| *to).collect();
        let hashed = |at: &usize| TaskHash::from(format!("h{at}"));
        let hits = waited_for.iter().map(|at| (hashed(at), CacheState::Hit));
        request.cache.extend(hits);
        let tasks = std::mem::take(&mut request.tasks);
        request.tasks = tasks.map_tasks(|key, task| {
            let at = read_position(&key.package);
            let waits = edges.iter().filter(|(from, _)| *from == at);
            TurboTask {
                hash: waited_for.contains(&at).then(|| hashed(&at)),
                deps: waits.map(|(_, to)| TaskIndex(*to)).collect(),
                ..task
            }
        });
    }

    /// Places each package in `packages/<name>` and adds the package edges as
    /// workspace dependencies.
    fn build_workspace(&self) -> WorkspaceLayout {
        let places = (0..usize::from(self.packages)).map(|at| {
            let name = name_package(at);
            (name.clone(), format!("packages/{name}"))
        });
        let mut workspace = WorkspaceLayout {
            dirs: places.collect(),
            ..WorkspaceLayout::default()
        };
        for (from, to) in self.order_edges(&self.package_edges) {
            let deps = workspace.deps.entry(name_package(from)).or_default();
            deps.push(name_package(to));
        }
        workspace
    }

    /// Builds the request; its tasks are `p00000#t` onward.
    fn build_request(&self) -> PlanRequest {
        let count = ReportCount(u32::from(self.packages));
        let mut request = PlanRequest::from_unlimited_pool(count);
        self.build_tasks(&mut request);
        request.workspace = self.build_workspace();
        request.sparse.clone_from(&self.rules);
        request.shards = self.shards;
        let pools = request.pools.iter_mut();
        pools.for_each(|pool| pool.checkout = self.checkout);
        request
    }

    /// Returns whether the entry's job gets a sparse set: the rules are on, the
    /// pool is sparse, and the packages it needs are within the share.
    fn keeps_set(&self, entry: &MatrixEntry) -> bool {
        let share = self.rules.as_ref().map(|rules| rules.max_share);
        let needed = self.find_needed_packages(entry).len();
        let total = usize::from(self.packages);
        let beyond = share.is_none_or(|share| {
            let percent = usize::from(u8::from(share));
            needed.saturating_mul(100) > total.saturating_mul(percent)
        });
        self.checkout == PoolCheckout::Sparse && !beyond
    }

    /// Returns the positions of the packages whose directories the entry's
    /// tasks need: each task's package, the packages of the tasks it waits for,
    /// and everything those depend on.
    fn find_needed_packages(&self, entry: &MatrixEntry) -> BTreeSet<usize> {
        let task_edges = self.order_edges(&self.task_edges);
        let package_edges = self.order_edges(&self.package_edges);
        let tasks = entry.tasks.iter();
        let mut seen: BTreeSet<usize> =
            tasks.map(|task| read_position(&task.id.package)).collect();
        for edges in [&task_edges, &package_edges] {
            loop {
                let before = seen.len();
                let reached =
                    edges.iter().filter(|(from, _)| seen.contains(from));
                let more: Vec<usize> = reached.map(|(_, to)| *to).collect();
                seen.extend(more);
                if seen.len() == before {
                    break;
                }
            }
        }
        seen
    }
}

#[test]
fn every_task_has_its_package_and_everything_it_waits_for_or_depends_on() {
    check!().with_type::<SparseCase>().for_each(|case| {
        let plan = case.build_request().plan_shards().unwrap();
        for shard in &plan.shards {
            let lines: BTreeSet<&str> = shard.entry.sparse.lines().collect();
            if !case.keeps_set(&shard.entry) {
                assert!(shard.entry.sparse.is_empty());
                continue;
            }
            for at in case.find_needed_packages(&shard.entry) {
                let dir = format!("/packages/{}/", name_package(at));
                let covered = lines.iter().any(|line| dir.starts_with(line));
                assert!(covered, "{dir} in {lines:?}");
            }
        }
    });
}

#[test]
fn the_base_leads_every_set_and_no_pattern_repeats() {
    check!().with_type::<SparseCase>().for_each(|case| {
        let plan = case.build_request().plan_shards().unwrap();
        let Some(rules) = case.rules.as_ref() else {
            return;
        };
        let kept = plan.shards.iter().filter(|s| case.keeps_set(&s.entry));
        for shard in kept {
            let lines: Vec<&str> = shard.entry.sparse.lines().collect();
            let unique: BTreeSet<&str> = lines.iter().copied().collect();
            assert_eq!(lines.len(), unique.len());
            for pattern in &rules.base {
                assert!(unique.contains(pattern.as_str()));
            }
        }
    });
}

#[test]
fn without_rules_or_on_a_full_pool_no_entry_has_a_sparse_set() {
    check!().with_type::<SparseCase>().for_each(|case| {
        let off = SparseCase {
            rules: None,
            ..case.clone()
        };
        let full = SparseCase {
            checkout: PoolCheckout::Full,
            ..case.clone()
        };
        for each in [off, full] {
            let plan = each.build_request().plan_shards().unwrap();
            assert!(plan.shards.iter().all(|s| s.entry.sparse.is_empty()));
        }
    });
}

#[test]
fn the_matrix_never_carries_a_sparse_set_or_a_task() {
    check!().with_type::<SparseCase>().for_each(|case| {
        let plan = case.build_request().plan_shards().unwrap();
        let attempt = PlanLocation {
            attempt: RunAttempt(1),
            step: PlanStep {
                job: "plan".to_owned(),
                action: "__run".to_owned(),
            },
            store: PlanStore::Turbo,
        };
        let none = OutputBytes(0);
        let routed = plan.route_outputs(&attempt, LeftOutput::Omitted, none);
        let json = serde_json::to_string(&routed.unwrap().matrices).unwrap();
        for key in ["\"sparse\"", "\"tasks\"", "\"hash\""] {
            assert!(!json.contains(key), "{key} in {json}");
        }
    });
}
