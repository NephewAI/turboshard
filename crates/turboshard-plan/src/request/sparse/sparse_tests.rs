//! Property tests for the sparse-checkout patterns of a set of tasks.

use std::collections::BTreeSet;

use bolero::check;
use bolero_generator::{TypeGenerator, produce};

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
            let rules = &widen_share(rules);
            let mut layout = layout.clone();
            place_every_package(&mut layout, tasks);
            let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
            let set = rules.list_patterns(&layout, &ids).unwrap();
            for pattern in &rules.base {
                assert!(set.contains(pattern.as_str()));
            }
            for package in grow_closure(&layout, &ids) {
                let dir = layout.dirs.get(&package).unwrap();
                let wanted = format!("/{dir}/");
                assert!(
                    set.iter().any(|line| wanted.starts_with(line.as_str()))
                );
            }
        });
}

#[test]
fn the_whole_repository_is_needed_when_a_reached_package_has_no_directory() {
    check!()
        .with_type::<(SparseCheckout, WorkspaceLayout, Vec<TaskKey>)>()
        .for_each(|(rules, layout, tasks)| {
            let rules = &widen_share(rules);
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
            let rules = &widen_share(rules);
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
        let packages = BTreeSet::from([&package]);
        let pattern = layout
            .list_dir_patterns(&packages)
            .and_then(|patterns| patterns.into_iter().next());
        assert_eq!(pattern.is_none(), dir.is_empty());
        if let Some(pattern) = pattern {
            let inner = pattern.strip_prefix('/').unwrap();
            let inner = inner.strip_suffix('/').unwrap();
            assert_eq!(&unescape_pattern(inner), dir);
        }
    });
}

/// Gives the rules a share that no set can exceed.
fn widen_share(rules: &SparseCheckout) -> SparseCheckout {
    SparseCheckout {
        max_share: PackageShare::try_from(100).unwrap(),
        ..rules.clone()
    }
}

#[test]
fn a_set_over_the_share_is_dropped_and_any_other_is_kept() {
    check!()
        .with_type::<(SparseCheckout, WorkspaceLayout, Vec<TaskKey>)>()
        .for_each(|(rules, layout, tasks)| {
            let mut layout = layout.clone();
            place_every_package(&mut layout, tasks);
            let ids: BTreeSet<&TaskKey> = tasks.iter().collect();
            let covered = grow_closure(&layout, &ids).len();
            let placed = layout.dirs.values().filter(|d| !d.is_empty()).count();
            let share = usize::from(u8::from(rules.max_share));
            let beyond =
                covered.saturating_mul(100) > placed.saturating_mul(share);
            assert_eq!(rules.list_patterns(&layout, &ids).is_none(), beyond);
        });
}

/// Package directories as paths of up to three segments, and which of them a
/// shard picks.
#[derive(Debug, Clone, TypeGenerator)]
struct PackageTree {
    #[generator(
        produce::<BTreeSet<_>>()
            .with()
            .values(produce::<Vec<_>>().with().values(0u8..3).len(1usize..=3))
            .len(1usize..=8)
    )]
    dirs: BTreeSet<Vec<u8>>,
    #[generator(produce::<Vec<_>>().with().len(0usize..=8))]
    picks: Vec<bool>,
}

impl PackageTree {
    /// Places each directory as a package, and returns the layout with the
    /// picked packages.
    fn build_layout(&self) -> (WorkspaceLayout, BTreeSet<PackageName>) {
        let text = |dir: &Vec<u8>| {
            let parts: Vec<String> = dir.iter().map(u8::to_string).collect();
            parts.join("/")
        };
        let mut layout = WorkspaceLayout::default();
        let mut picked = BTreeSet::new();
        for (at, dir) in self.dirs.iter().enumerate() {
            let name = PackageName::from(format!("p{at}"));
            layout.dirs.insert(name.clone(), text(dir));
            if self.picks.get(at).copied().unwrap_or(false) {
                picked.insert(name);
            }
        }
        (layout, picked)
    }
}

/// Returns whether the pattern `/<dir>/` holds `inside`.
fn holds_dir(pattern: &str, inside: &str) -> bool {
    let dir = pattern.trim_matches('/');
    inside == dir || inside.starts_with(&format!("{dir}/"))
}

#[test]
fn collapsing_never_drops_a_picked_package() {
    check!().with_type::<PackageTree>().for_each(|tree| {
        let (layout, picked) = tree.build_layout();
        let names = picked.iter().collect();
        let patterns = layout.list_dir_patterns(&names).unwrap();
        for name in &picked {
            let dir = layout.dirs.get(name).unwrap();
            assert!(patterns.iter().any(|p| holds_dir(p, dir)), "{dir}");
        }
    });
}

#[test]
fn a_directory_stands_in_for_its_packages_only_when_every_one_is_picked() {
    check!().with_type::<PackageTree>().for_each(|tree| {
        let (layout, picked) = tree.build_layout();
        let names = picked.iter().collect();
        let patterns = layout.list_dir_patterns(&names).unwrap();
        let chosen: BTreeSet<&String> =
            picked.iter().filter_map(|n| layout.dirs.get(n)).collect();
        for pattern in &patterns {
            if chosen.iter().any(|dir| pattern.trim_matches('/') == *dir) {
                continue;
            }
            let under: Vec<&String> = layout
                .dirs
                .values()
                .filter(|each| holds_dir(pattern, each))
                .collect();
            assert!(under.len() >= 2, "{pattern}");
            assert!(under.iter().all(|each| chosen.contains(each)));
        }
    });
}

/// Places the directories as the packages `p0`, `p1` and so on.
fn place_dirs(dirs: &[&str]) -> WorkspaceLayout {
    let named = dirs.iter().enumerate();
    WorkspaceLayout {
        dirs: named
            .map(|(at, dir)| {
                (PackageName::from(format!("p{at}")), (*dir).into())
            })
            .collect(),
        ..WorkspaceLayout::default()
    }
}

#[test]
fn a_full_parent_collapses_and_a_partial_one_does_not() {
    let layout = place_dirs(&["apps/a", "apps/b", "libs/c"]);
    check!()
        .with_type::<[bool; 3]>()
        .exhaustive()
        .for_each(|picks| {
            let names: Vec<PackageName> = picks
                .iter()
                .enumerate()
                .filter(|(_, picked)| **picked)
                .map(|(at, _)| PackageName::from(format!("p{at}")))
                .collect();
            let listed = layout.list_dir_patterns(&names.iter().collect());
            let [a, b, c] = *picks;
            let apps = match (a, b) {
                (true, true) => vec!["/apps/"],
                (true, false) => vec!["/apps/a/"],
                (false, true) => vec!["/apps/b/"],
                (false, false) => vec![],
            };
            let libs = if c { vec!["/libs/c/"] } else { vec![] };
            let wanted: Vec<&str> = apps.into_iter().chain(libs).collect();
            assert_eq!(listed.unwrap(), wanted);
        });
}
