//! Property tests for the sparse-checkout patterns of a set of tasks.

use std::collections::BTreeSet;

use bolero::check;

use super::*;

/// The packages of the tasks and everything they depend on, found by growing
/// the set until it stops changing.
fn grow_closure(
    layout: &WorkspaceLayout,
    tasks: &BTreeSet<&TaskKey>,
) -> BTreeSet<PackageName> {
    let mut set: BTreeSet<PackageName> =
        tasks.iter().map(|id| id.package.clone()).collect();
    loop {
        let before = set.len();
        let more: Vec<PackageName> = set
            .iter()
            .flat_map(|package| layout.deps.get(package).into_iter().flatten())
            .cloned()
            .collect();
        set.extend(more);
        if set.len() == before {
            return set;
        }
    }
}

/// Gives every package the tasks reach a directory that is not the root.
fn place_every_package(layout: &mut WorkspaceLayout, tasks: &[TaskKey]) {
    let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
    for package in grow_closure(layout, &ids) {
        let dir = layout.dirs.entry(package).or_default();
        if dir.is_empty() {
            "d".clone_into(dir);
        }
    }
}

#[test]
fn the_set_holds_the_base_and_the_directory_of_every_package_the_tasks_reach() {
    check!()
        .with_type::<(SparseCheckout, WorkspaceLayout, Vec<TaskKey>)>()
        .for_each(|(rules, layout, tasks)| {
            let mut layout = layout.clone();
            place_every_package(&mut layout, tasks);
            let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
            let set = rules.list_patterns(&layout, &ids).unwrap();
            for pattern in &rules.base {
                assert!(set.contains(pattern.as_str()));
            }
            for package in grow_closure(&layout, &ids) {
                let dir = layout.dirs.get(&package).unwrap();
                assert!(set.contains(&format!("/{dir}/")));
            }
        });
}

#[test]
fn the_whole_repository_is_needed_when_a_reached_package_has_no_directory() {
    check!()
        .with_type::<(SparseCheckout, WorkspaceLayout, Vec<TaskKey>)>()
        .for_each(|(rules, layout, tasks)| {
            let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
            let unplaced = grow_closure(layout, &ids).into_iter().any(|name| {
                layout.dirs.get(&name).is_none_or(String::is_empty)
            });
            assert_eq!(rules.list_patterns(layout, &ids).is_none(), unplaced);
        });
}

#[test]
fn reads_and_extras_of_the_tasks_are_in_the_set() {
    check!()
        .with_type::<(SparseCheckout, WorkspaceLayout, Vec<TaskKey>)>()
        .for_each(|(rules, layout, tasks)| {
            let mut layout = layout.clone();
            place_every_package(&mut layout, tasks);
            let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
            let set = rules.list_patterns(&layout, &ids).unwrap();
            let packages = grow_closure(&layout, &ids);
            let wanted = ids
                .iter()
                .flat_map(|id| {
                    let named =
                        rules.extra.tasks.get(&RateKey::Task(id.task.clone()));
                    let by_id =
                        rules.extra.tasks.get(&RateKey::Id((*id).clone()));
                    let read = layout.reads.get(*id);
                    [named, by_id, read].into_iter().flatten().flatten()
                })
                .chain(
                    packages
                        .iter()
                        .filter_map(|package| rules.extra.packages.get(package))
                        .flatten(),
                );
            for pattern in wanted {
                assert!(set.contains(pattern.as_str()));
            }
        });
}

#[test]
fn the_rules_read_back_from_their_json() {
    check!().with_type::<SparseCheckout>().for_each(|rules| {
        let text = serde_json::to_string(rules).unwrap();
        let again: SparseCheckout = serde_json::from_str(&text).unwrap();
        assert_eq!(&again, rules);
    });
}

#[test]
fn a_pattern_loads_exactly_when_it_is_one_non_empty_line() {
    check!().with_type::<String>().for_each(|raw| {
        let made = SparsePattern::try_from(raw.clone());
        let one_line = !raw.is_empty() && !raw.contains(['\n', '\r']);
        assert_eq!(made.is_ok(), one_line);
        for each in [format!("{raw}\n"), format!("a{raw}"), String::new()] {
            let again = SparsePattern::try_from(each.clone());
            assert_eq!(
                again.is_ok(),
                !each.is_empty() && !each.contains(['\n', '\r'])
            );
        }
    });
}

/// Reads an escaped pattern back: a backslash makes the next character plain.
fn unescape_pattern(pattern: &str) -> String {
    let mut plain = String::new();
    let mut chars = pattern.chars();
    while let Some(each) = chars.next() {
        if each == '\\' {
            plain.extend(chars.next());
        } else {
            plain.push(each);
        }
    }
    plain
}

#[test]
fn a_directory_reads_back_from_its_escaped_pattern() {
    check!().with_type::<String>().for_each(|dir| {
        let mut layout = WorkspaceLayout::default();
        let package = PackageName::from("p");
        layout.dirs.insert(package.clone(), dir.clone());
        let pattern = layout.build_dir_pattern(&package);
        assert_eq!(pattern.is_none(), dir.is_empty());
        if let Some(pattern) = pattern {
            let inner = pattern.strip_prefix('/').unwrap();
            let inner = inner.strip_suffix('/').unwrap();
            assert_eq!(&unescape_pattern(inner), dir);
        }
    });
}
