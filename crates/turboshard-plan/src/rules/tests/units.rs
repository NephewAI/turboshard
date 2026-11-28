//! Properties of the units the rules form.

use std::collections::{BTreeMap, BTreeSet};

use bolero::check;

use crate::rules::{CapIx, PackageIx, RuleFacts, TaskIx, WeighedMillis};

/// The sets of host needs among each unit's tasks.
type HostSets = BTreeMap<TaskIx, BTreeSet<BTreeSet<CapIx>>>;

#[test]
fn units_partition_the_tasks_and_honour_every_merge() {
    check!().with_type::<RuleFacts>().for_each(|facts| {
        let answers = facts.clone().solve_rules();
        let tasks: BTreeSet<TaskIx> = facts.tasks.iter().copied().collect();
        assert_eq!(
            answers.roots.keys().copied().collect::<BTreeSet<_>>(),
            tasks
        );
        answers.roots.iter().for_each(|(task, root)| {
            assert!(root <= task);
            assert_eq!(answers.roots.get(root), Some(root));
        });
        let pairs =
            tasks.iter().flat_map(|a| tasks.iter().map(move |b| (a, b)));
        pairs
            .filter(|(a, b)| facts.may_join(&answers, **a, **b))
            .for_each(|(a, b)| {
                assert_eq!(answers.roots.get(a), answers.roots.get(b));
            });
    });
}

#[test]
fn a_unit_holds_one_set_of_host_needs() {
    check!().with_type::<RuleFacts>().for_each(|facts| {
        let answers = facts.clone().solve_rules();
        let hosts = |task: &TaskIx| -> BTreeSet<CapIx> {
            let needs = answers.needs.get(task).into_iter().flatten();
            needs
                .filter(|cap| facts.hosts.contains(cap))
                .copied()
                .collect()
        };
        let by_root = answers.roots.iter().fold(
            HostSets::new(),
            |mut by_root, (task, root)| {
                by_root.entry(*root).or_default().insert(hosts(task));
                by_root
            },
        );
        assert!(by_root.values().all(|sets| sets.len() == 1));
    });
}

#[test]
fn with_the_shared_prerequisite_rule_off_a_unit_holds_one_package() {
    check!().with_type::<RuleFacts>().for_each(|facts| {
        let one_each: BTreeMap<TaskIx, PackageIx> =
            facts.packages.iter().rev().copied().collect();
        let facts = RuleFacts {
            threshold: None,
            packages: one_each.into_iter().collect(),
            ..facts.clone()
        };
        let answers = facts.clone().solve_rules();
        let package = |task: &TaskIx| {
            facts
                .packages
                .iter()
                .find(|(at, _)| at == task)
                .map(|(_, p)| *p)
        };
        answers.roots.iter().for_each(|(task, root)| {
            assert_eq!(package(task), package(root));
        });
    });
}

#[test]
fn a_heavy_shared_prerequisite_joins_its_dependents() {
    check!().with_type::<(RuleFacts, WeighedMillis)>().for_each(
        |(facts, limit)| {
            let off = RuleFacts {
                threshold: None,
                planned: Vec::new(),
                ..facts.clone()
            };
            let answers = off.clone().solve_rules();
            assert!(answers.roots.iter().all(|(task, root)| task == root));
            let on = RuleFacts {
                threshold: Some(*limit),
                planned: Vec::new(),
                ..facts.clone()
            };
            let answers = on.clone().solve_rules();
            let tasks = &on.tasks;
            let pairs =
                tasks.iter().flat_map(|a| tasks.iter().map(move |b| (a, b)));
            pairs
                .filter(|(a, b)| on.may_join(&answers, **a, **b))
                .for_each(|(a, b)| {
                    assert_eq!(answers.roots.get(a), answers.roots.get(b));
                });
        },
    );
}
