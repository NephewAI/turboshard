//! The search for the first mismatched task, and how its causes read.

use std::collections::BTreeMap;
use std::time::Duration;

use bolero::check;
use rstest::rstest;
use turbopath::AbsoluteSystemPathBuf;
use turboshard_plan::{
    EnvVar, MatrixEntry, MatrixTask, ShortHash, TaskHash, TaskHashParts,
    TaskKey, TaskPromotion,
};

use super::{
    CauseReport, DependencyChange, EnvChange, HashCause, HashMismatch,
    HashPart, InputChange, PartChange,
};
use crate::TurboSettings;
use crate::lib_tests::helpers::build_timed_entry;
use crate::shard::shared_walk::SharedWalk;
use crate::shard::{
    InputPath, RunSummary, SummaryHashParts, SummaryTask, TaskHashing,
};

/// Builds the full hash that has `value` as its first two hex digits.
fn build_hash(value: u8) -> String {
    format!("{value:02x}abcdef0123456789")
}

/// Builds a task key from `package#task`.
fn parse_key(text: &str) -> TaskKey {
    text.parse().unwrap()
}

/// The components that a task has unless a case changes one.
const BASE: [&str; 3] = ["g1", "d1", "x1"];

/// The first line of the cause that dependency tasks make.
const DEPENDENCIES: &str =
    "dependency task hashes differ, and this task's hash includes them:";

/// Builds the plan's parts from the full hashes of the base, with `env` pairs.
fn plan_parts(base: [&str; 3], env: &[&str]) -> TaskHashParts {
    TaskHashParts::from_full_hashes(
        base[0],
        Some(base[2]),
        base[1],
        env.iter().copied(),
    )
}

/// Returns the base components as the summary records them.
fn base_parts() -> SummaryHashParts {
    summary_parts(BASE, &[])
}

/// Builds the summary's record of the same parts.
fn summary_parts(base: [&str; 3], env: &[&str]) -> SummaryHashParts {
    SummaryHashParts {
        global_hash: base[0].to_owned(),
        external_deps_hash: Some(base[2].to_owned()),
        definition_hash: base[1].to_owned(),
        env: env.iter().map(|pair| (*pair).to_owned()).collect(),
    }
}

/// A task of an entry: its id, its hash and its parts.
type PlannedTask<'a> = (&'a str, &'a str, Option<TaskHashParts>);

/// What a case expects: the root task and the first line of each cause, or
/// `None` when no task differs.
type Expected<'a> = Option<(&'a str, Vec<&'a str>)>;

/// Builds the entry that runs `tasks`, which each carry a hash and parts, and
/// that depends on the outside tasks `outside`.
fn build_entry(
    tasks: &[PlannedTask<'_>],
    outside: &[(&str, &str)],
) -> MatrixEntry {
    let mut entry = build_timed_entry(&[]);
    entry.tasks = tasks
        .iter()
        .map(|(id, hash, parts)| MatrixTask {
            id: parse_key(id),
            promotion: TaskPromotion::default(),
            hash: Some(TaskHash::from(*hash)),
            parts: parts.clone(),
            rank: Duration::from_secs(1),
            env: BTreeMap::new(),
        })
        .collect();
    entry.dependencies = outside
        .iter()
        .map(|(id, hash)| (parse_key(id), TaskHash::from(*hash)))
        .collect();
    entry
}

/// Builds the summary task that turbo wrote for `id`.
fn build_summary_task(
    id: &str,
    hash: &str,
    dependencies: &[&str],
    parts: Option<SummaryHashParts>,
) -> SummaryTask {
    SummaryTask {
        task_id: parse_key(id),
        hash: Some(TaskHash::from(hash)),
        execution: None,
        hashing: TaskHashing {
            dependencies: dependencies.iter().map(|id| parse_key(id)).collect(),
            hash_parts: parts,
            ..TaskHashing::default()
        },
    }
}

/// Returns the first line of each cause's text.
fn read_headlines(mismatch: &HashMismatch) -> Vec<String> {
    mismatch
        .causes
        .iter()
        .map(|cause| cause.to_string().lines().next().unwrap().to_owned())
        .collect()
}

#[rstest]
#[case::nothing_differs(
    build_entry(&[("a#build", "h1", None)], &[]),
    vec![build_summary_task("a#build", "h1", &[], None)],
    None
)]
#[case::a_task_that_the_plan_has_no_hash_for_is_not_compared(
    {
        let mut entry = build_entry(&[("a#build", "h1", None)], &[]);
        entry.tasks[0].hash = None;
        entry
    },
    vec![build_summary_task("a#build", "h2", &[], None)],
    None
)]
#[case::the_plan_has_no_parts(
    build_entry(&[("a#build", "h1", None)], &[]),
    vec![build_summary_task("a#build", "h2", &[], Some(base_parts()))],
    Some(("a#build", vec![]))
)]
#[case::the_global_hash(
    build_entry(&[("a#build", "h1", Some(plan_parts(BASE, &[])))], &[]),
    vec![build_summary_task(
        "a#build", "h2", &[],
        Some(summary_parts(["g2", BASE[1], BASE[2]], &[])),
    )],
    Some(("a#build", vec!["global hash differs: plan g1, shard g2"]))
)]
#[case::the_external_dependencies_hash(
    build_entry(&[("a#build", "h1", Some(plan_parts(BASE, &[])))], &[]),
    vec![build_summary_task(
        "a#build", "h2", &[],
        Some(summary_parts([BASE[0], BASE[1], "x2"], &[])),
    )],
    Some((
        "a#build",
        vec!["external dependencies hash differs: plan x1, shard x2"],
    ))
)]
#[case::the_definition(
    build_entry(&[("a#build", "h1", Some(plan_parts(BASE, &[])))], &[]),
    vec![build_summary_task(
        "a#build", "h2", &[],
        Some(summary_parts([BASE[0], "d2", BASE[2]], &[])),
    )],
    Some((
        "a#build",
        vec!["resolved task definition differs: plan d1, shard d2"],
    ))
)]
#[case::an_env_value(
    build_entry(
        &[("a#build", "h1", Some(plan_parts(BASE, &["SEED=11111111aaaa"])))],
        &[]
    ),
    vec![build_summary_task(
        "a#build", "h2", &[],
        Some(summary_parts(BASE, &["SEED=22222222bbbb"])),
    )],
    Some(("a#build", vec!["hashed env vars differ:"]))
)]
#[case::a_dependency_that_runs_elsewhere(
    build_entry(
        &[("a#test", "h1", Some(plan_parts(BASE, &[])))],
        &[("a#build", "b1")]
    ),
    vec![
        build_summary_task("a#build", "b2", &[], None),
        build_summary_task("a#test", "h2", &["a#build"], Some(base_parts())),
    ],
    Some((
        "a#test",
        vec![DEPENDENCIES],
    ))
)]
#[case::a_dependency_that_runs_elsewhere_and_matches(
    build_entry(
        &[("a#test", "h1", Some(plan_parts(BASE, &[])))],
        &[("a#build", "b1")]
    ),
    vec![
        build_summary_task("a#build", "b1", &[], None),
        build_summary_task("a#test", "h2", &["a#build"], Some(base_parts())),
    ],
    Some(("a#test", vec![]))
)]
#[case::the_dependency_is_the_root_even_when_its_id_sorts_later(
    build_entry(
        &[
            ("a#test", "t1", Some(plan_parts(BASE, &[]))),
            ("z#build", "b1", Some(plan_parts(BASE, &[]))),
        ],
        &[]
    ),
    vec![
        build_summary_task(
            "z#build", "b2", &[],
            Some(summary_parts(["g2", BASE[1], BASE[2]], &[])),
        ),
        build_summary_task("a#test", "t2", &["z#build"], Some(base_parts())),
    ],
    Some((
        "z#build",
        vec!["global hash differs: plan g1, shard g2"],
    ))
)]
fn the_first_task_that_does_not_inherit_its_difference_is_named_with_its_causes(
    #[case] entry: MatrixEntry,
    #[case] tasks: Vec<SummaryTask>,
    #[case] expected: Expected<'_>,
) {
    let found = HashMismatch::find_in_summary(
        &entry,
        &RunSummary {
            tasks,
            bases: BTreeMap::new(),
        },
    );
    let actual = found
        .as_ref()
        .map(|mismatch| (mismatch.task.to_string(), read_headlines(mismatch)));
    let expected = expected.map(|(task, lines)| {
        (
            task.to_owned(),
            lines.into_iter().map(str::to_owned).collect(),
        )
    });
    assert_eq!(actual, expected);
}

/// What the plan and the shard hold under one key: a value that stands for a
/// hash, or nothing.
type Held = (Option<u8>, Option<u8>);

/// Picks what one side holds.
type Side = fn(&Held) -> Option<u8>;

/// Builds the short hash of the full hash that `value` stands for.
fn build_short(value: u8) -> ShortHash {
    ShortHash::from_full_hash(&build_hash(value))
}

/// Builds the map of file path to full hash that one side of `pairs` holds.
fn build_files(pairs: &[Held], side: Side) -> BTreeMap<InputPath, String> {
    pairs
        .iter()
        .enumerate()
        .filter_map(|(at, pair)| {
            Some((InputPath(format!("f{at}")), build_hash(side(pair)?)))
        })
        .collect()
}

/// Returns the change that file `at` of the package `pkg` should make.
fn expect_change(at: usize, held: Held) -> Option<InputChange> {
    let path = format!("pkg/f{at}");
    match held {
        (Some(left), Some(right)) if left != right => {
            Some(InputChange::Changed {
                path,
                plan: build_short(left),
                shard: build_short(right),
            })
        }
        (Some(left), None) => Some(InputChange::Missing {
            path,
            plan: build_short(left),
        }),
        (None, Some(right)) => Some(InputChange::Extra {
            path,
            shard: build_short(right),
        }),
        _ => None,
    }
}

#[test]
fn files_are_listed_exactly_when_their_hash_differs_or_one_side_lacks_them() {
    check!().with_type::<Vec<Held>>().for_each(|pairs| {
        let plan = build_files(pairs, |pair| pair.0);
        let shard = build_files(pairs, |pair| pair.1);
        let changes = InputChange::list_changes("pkg", &plan, &shard);
        let mut expected: Vec<_> = pairs
            .iter()
            .enumerate()
            .filter_map(|(at, held)| expect_change(at, *held))
            .collect();
        expected.sort_by_key(ToString::to_string);
        let mut listed = changes.clone();
        listed.sort_by_key(ToString::to_string);
        assert_eq!(listed, expected);
        let paths: Vec<_> = changes.iter().map(ToString::to_string).collect();
        assert!(paths.is_sorted_by_key(|text| {
            text.split_whitespace().nth(1).map(str::to_owned)
        }));
    });
}

#[test]
fn a_file_in_the_root_package_is_named_without_a_directory() {
    let plan =
        BTreeMap::from([(InputPath(String::from("a.txt")), build_hash(1))]);
    let changes = InputChange::list_changes("", &plan, &BTreeMap::new());
    let paths = changes.iter().map(ToString::to_string);
    assert!(
        paths
            .into_iter()
            .all(|text| text.contains("missing  a.txt  "))
    );
}

#[test]
fn env_changes_name_the_vars_and_never_show_a_hash() {
    check!().with_type::<Vec<Held>>().for_each(|pairs| {
        let held = |side: Side| {
            let vars = pairs.iter().enumerate().filter_map(|(at, pair)| {
                Some((EnvVar::from(format!("E{at}")), build_short(side(pair)?)))
            });
            vars.collect::<BTreeMap<_, _>>()
        };
        let (plan, shard) = (held(|pair| pair.0), held(|pair| pair.1));
        let changes = EnvChange::list_changes(&plan, &shard);
        let named = pairs.iter().filter(|(left, right)| left != right);
        assert_eq!(changes.len(), named.count());
        let text = HashCause::Env(changes).to_string();
        plan.values().chain(shard.values()).for_each(|hash| {
            assert!(!text.contains(hash.0.as_str()), "{text}");
        });
    });
}

#[test]
fn a_dependency_is_a_change_exactly_when_its_hashes_differ() {
    check!().with_type::<(TaskKey, u8, u8)>().for_each(
        |(task, left, right)| {
            let plan = TaskHash::from(build_hash(*left));
            let shard = TaskHash::from(build_hash(*right));
            let change = DependencyChange::compare_hashes(task, &plan, &shard);
            assert_eq!(change.is_some(), left != right);
        },
    );
}

#[test]
fn a_cause_that_lists_many_entries_counts_the_ones_it_does_not_show() {
    let changes: Vec<_> = (0..25)
        .map(|at| EnvChange::Differs(EnvVar::from(format!("E{at:02}"))))
        .collect();
    let text = HashCause::Env(changes).to_string();
    assert_eq!(text.lines().count(), 1 + 20 + 1);
    assert!(text.ends_with("... and 5 more"), "{text}");
}

/// Builds the causes that are one hash each.
fn build_part_causes() -> Vec<HashCause> {
    let part = |part, plan, shard, resolved: Option<&str>| {
        HashCause::Part(PartChange {
            part,
            plan,
            shard,
            resolved: resolved.map(str::to_owned),
        })
    };
    vec![
        part(
            HashPart::Global,
            Some(build_short(1)),
            Some(build_short(2)),
            None,
        ),
        part(
            HashPart::ExternalDependencies,
            Some(build_short(9)),
            None,
            None,
        ),
        part(
            HashPart::Definition,
            Some(build_short(10)),
            Some(build_short(11)),
            Some(r#"{"outputs":["dist/**"]}"#),
        ),
    ]
}

/// Builds the causes that list dependency tasks, files and variables.
fn build_listed_causes() -> Vec<HashCause> {
    let file = |name: &str| format!("packages/agent/src/{name}");
    vec![
        HashCause::Dependencies(vec![DependencyChange {
            task: parse_key("@nephew/shared#build"),
            plan: build_short(3),
            shard: build_short(4),
        }]),
        HashCause::Inputs(vec![
            InputChange::Changed {
                path: file("seed.ts"),
                plan: build_short(5),
                shard: build_short(6),
            },
            InputChange::Missing {
                path: file("old.ts"),
                plan: build_short(7),
            },
            InputChange::Extra {
                path: file("scratch.ts"),
                shard: build_short(8),
            },
        ]),
        HashCause::Env(vec![
            EnvChange::Differs(EnvVar::from("NEPHEW_TEST_SEED")),
            EnvChange::PlanOnly(EnvVar::from("CI_FLAG")),
            EnvChange::ShardOnly(EnvVar::from("LOCAL_FLAG")),
        ]),
    ]
}

#[test]
fn every_kind_of_cause_reads_as_one_block_under_the_error() {
    let mut causes = build_part_causes();
    causes.extend(build_listed_causes());
    causes.sort();
    insta::assert_snapshot!("every_cause", CauseReport(&causes).to_string());
    let unreadable = [HashCause::InputsUnreadable(String::from(
        "git clone exited with exit status: 128",
    ))];
    insta::assert_snapshot!(
        "unreadable_inputs",
        CauseReport(&unreadable).to_string()
    );
    insta::assert_snapshot!("unexplained", CauseReport(&[]).to_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_checkout_that_cannot_be_cloned_is_named_as_unreadable_inputs() {
    let directory = tempfile::tempdir().unwrap();
    let root = AbsoluteSystemPathBuf::try_from(directory.path()).unwrap();
    let settings = TurboSettings::default();
    let walk = SharedWalk::new(&root, &settings);
    let entry = build_entry(&[("a#build", "h1", None)], &[]);
    let tasks = vec![build_summary_task("a#build", "h2", &[], None)];
    let summary = RunSummary {
        tasks,
        bases: BTreeMap::new(),
    };
    let found = HashMismatch::find_in_summary(&entry, &summary).unwrap();
    let mismatch = found.with_input_changes(&walk, &summary).await;
    assert!(
        matches!(
            mismatch.causes.as_slice(),
            [HashCause::InputsUnreadable(reason)] if reason.contains("clone")
        ),
        "{mismatch:?}"
    );
}
