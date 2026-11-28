//! Properties of the units the rules form.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;

use crate::rules::{CapIx, Facts, PackageIx, TaskIx, Weighed};

/// The sets of host needs among each unit's tasks.
type HostSets = BTreeMap<TaskIx, BTreeSet<BTreeSet<CapIx>>>;

#[test]
fn units_partition_the_tasks_and_honour_every_merge() {
    check!().with_type::<Facts>().for_each(|facts| {
        let answers = facts.clone().solve();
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
        let answers = facts.clone().solve();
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
        let answers = facts.clone().solve();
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
            let answers = off.clone().solve();
            assert!(answers.roots.iter().all(|(task, root)| task == root));
            let on = Facts {
                threshold: Some(*limit),
                planned: Vec::new(),
                ..facts.clone()
            };
            let answers = on.clone().solve();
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
