//! Properties of the planner's rules.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;

use super::*;

/// The sets of host needs among each unit's tasks.
type HostSets = BTreeMap<TaskIx, BTreeSet<BTreeSet<CapIx>>>;

impl Facts {
    /// Whether the cap is tagged on the task or on a prerequisite reached through missed edges.
    fn traces(&self, task: TaskIx, cap: CapIx) -> bool {
        let mut seen = BTreeSet::new();
        let mut stack = vec![task];
        while let Some(at) = stack.pop() {
            if !seen.insert(at) {
                continue;
            }
            if self.tagged.contains(&(at, cap)) {
                return true;
            }
            stack.extend(
                self.missed
                    .iter()
                    .filter(|(from, _)| *from == at)
                    .map(|(_, to)| *to),
            );
        }
        false
    }

    /// The same facts with every list rotated and reversed, in another order.
    fn shuffled(&self, turn: usize) -> Self {
        fn turned<T: Clone>(items: &[T], turn: usize) -> Vec<T> {
            let mut items = items.to_vec();
            let by = turn.checked_rem(items.len()).unwrap_or(0);
            items.rotate_left(by);
            items.reverse();
            items
        }
        Self {
            tasks: turned(&self.tasks, turn),
            tagged: turned(&self.tagged, turn),
            pinned: turned(&self.pinned, turn),
            missed: turned(&self.missed, turn),
            planned: turned(&self.planned, turn),
            packages: turned(&self.packages, turn),
            weights: turned(&self.weights, turn),
            threshold: self.threshold,
            hosts: turned(&self.hosts, turn),
            pools: turned(&self.pools, turn),
            has: turned(&self.has, turn),
            refuses: turned(&self.refuses, turn),
        }
    }

    /// The host capabilities a task needs.
    fn host_needs(&self, answers: &Answers, task: TaskIx) -> BTreeSet<CapIx> {
        let needs = answers.needs.get(&task).into_iter().flatten();
        needs
            .filter(|cap| self.hosts.contains(cap))
            .copied()
            .collect()
    }

    /// Whether two tasks may share a unit: a planned same-package pair or a heavy shared prerequisite.
    fn may_join(
        &self,
        answers: &Answers,
        first: TaskIx,
        second: TaskIx,
    ) -> bool {
        let packages = |task: TaskIx| -> BTreeSet<PackageIx> {
            self.packages
                .iter()
                .filter(|(at, _)| *at == task)
                .map(|(_, package)| *package)
                .collect()
        };
        let same_package = self.planned.contains(&(first, second))
            && !packages(first).is_disjoint(&packages(second));
        let heavy = |prerequisite: TaskIx| {
            let weight = self
                .weights
                .iter()
                .filter(|(at, _)| *at == prerequisite)
                .map(|(_, ms)| *ms);
            self.threshold
                .is_some_and(|limit| weight.into_iter().any(|ms| ms > limit))
        };
        let shared = self.missed.iter().any(|(task, prerequisite)| {
            *task == first
                && self.missed.contains(&(second, *prerequisite))
                && heavy(*prerequisite)
        });
        let alike =
            self.host_needs(answers, first) == self.host_needs(answers, second);
        (same_package || shared) && alike
    }
}

#[test]
fn a_task_needs_its_tags_and_what_its_missed_prerequisites_need() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.solve();
        let needs = |task: &TaskIx| {
            answers.needs.get(task).cloned().unwrap_or_default()
        };
        for (task, cap) in &facts.tagged {
            assert!(needs(task).contains(cap));
        }
        for (task, prerequisite) in &facts.missed {
            assert!(needs(prerequisite).is_subset(&needs(task)));
        }
    });
}

#[test]
fn every_need_traces_back_to_a_tag() {
    check!().with_type::<Facts>().for_each(|facts| {
        for (task, caps) in &facts.solve().needs {
            for cap in caps {
                assert!(facts.traces(*task, *cap));
            }
        }
    });
}

#[test]
fn a_pool_is_eligible_exactly_when_it_has_every_host_need_and_refuses_none() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.solve();
        for task in &facts.tasks {
            let needs = answers.needs.get(task).cloned().unwrap_or_default();
            let pins = answers.pinned.get(task).cloned().unwrap_or_default();
            for pool in &facts.pools {
                let has = needs
                    .iter()
                    .filter(|cap| facts.hosts.contains(cap))
                    .all(|cap| facts.has.contains(&(*pool, *cap)));
                let refuses = needs
                    .iter()
                    .any(|cap| facts.refuses.contains(&(*pool, *cap)));
                let pinned = pins.iter().all(|pin| pin == pool);
                let eligible = answers
                    .eligible
                    .get(task)
                    .is_some_and(|pools| pools.contains(pool));
                assert_eq!(eligible, has && !refuses && pinned);
            }
        }
    });
}

#[test]
fn the_rules_give_the_same_answer_whatever_order_the_facts_arrive_in() {
    check!()
        .with_type::<(Facts, u8)>()
        .for_each(|(facts, turn)| {
            assert_eq!(
                facts.solve(),
                facts.shuffled(usize::from(*turn)).solve()
            );
        });
}

#[test]
fn units_partition_the_tasks_and_honour_every_merge() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.solve();
        let tasks: BTreeSet<TaskIx> = facts.tasks.iter().copied().collect();
        assert_eq!(
            answers.roots.keys().copied().collect::<BTreeSet<_>>(),
            tasks
        );
        for (task, root) in &answers.roots {
            assert!(root <= task);
            assert_eq!(answers.roots.get(root), Some(root));
        }
        for first in &tasks {
            for second in &tasks {
                if facts.may_join(&answers, *first, *second) {
                    assert_eq!(
                        answers.roots.get(first),
                        answers.roots.get(second)
                    );
                }
            }
        }
    });
}

#[test]
fn a_unit_holds_one_set_of_host_needs() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.solve();
        let hosts = |task: &TaskIx| -> BTreeSet<CapIx> {
            let needs = answers.needs.get(task).into_iter().flatten();
            needs
                .filter(|cap| facts.hosts.contains(cap))
                .copied()
                .collect()
        };
        let mut by_root: HostSets = BTreeMap::new();
        for (task, root) in &answers.roots {
            by_root.entry(*root).or_default().insert(hosts(task));
        }
        assert!(by_root.values().all(|sets| sets.len() == 1));
    });
}

#[test]
fn with_the_shared_prerequisite_rule_off_a_unit_holds_one_package() {
    check!().with_type::<Facts>().for_each(|facts| {
        let mut one_each: BTreeMap<TaskIx, PackageIx> = BTreeMap::new();
        for (task, package) in &facts.packages {
            one_each.entry(*task).or_insert(*package);
        }
        let facts = Facts {
            threshold: None,
            packages: one_each.into_iter().collect(),
            ..facts.clone()
        };
        let answers = facts.solve();
        let package = |task: &TaskIx| {
            facts
                .packages
                .iter()
                .find(|(at, _)| at == task)
                .map(|(_, p)| *p)
        };
        for (task, root) in &answers.roots {
            assert_eq!(package(task), package(root));
        }
    });
}

#[test]
fn a_heavy_shared_prerequisite_joins_its_dependents() {
    check!()
        .with_type::<(Facts, Weighed)>()
        .for_each(|(facts, limit)| {
            let off = Facts {
                threshold: None,
                planned: Vec::new(),
                ..facts.clone()
            };
            let answers = off.solve();
            assert!(answers.roots.iter().all(|(task, root)| task == root));
            let on = Facts {
                threshold: Some(*limit),
                planned: Vec::new(),
                ..facts.clone()
            };
            let answers = on.solve();
            for first in &on.tasks {
                for second in &on.tasks {
                    if on.may_join(&answers, *first, *second) {
                        assert_eq!(
                            answers.roots.get(first),
                            answers.roots.get(second)
                        );
                    }
                }
            }
        });
}
