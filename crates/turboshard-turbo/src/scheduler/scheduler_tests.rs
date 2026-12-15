//! The scheduler's task order, which is a property of any graph, and the
//! environment its gates hand a task, which is a table of layers.

mod helpers;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bolero::check;
use rstest::rstest;
use turborepo_engine::{Gate, Scheduler};
use turboshard_plan::{CapFlag, CapName, EnvVar, Rendered, TaskKey};

use self::helpers::ExportingSetups;
use self::helpers::dag::TaskDag;
use crate::lib_tests::helpers::{block_on_case, build_timed_entry};
use crate::scheduler::{SetupExports, ShardScheduler, TaskNeeds};

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_is_ready_and_nothing_ready_sorts_before_it() {
    check!().with_type::<TaskDag>().for_each(|dag| {
        let order = block_on_case(dag.run_at_concurrency(1));
        assert!(dag.is_well_ordered(&order), "{order:?}");
    });
}

#[rstest]
#[case::a_cheap_risky_task_starts_before_a_long_one(
    &[(1, true), (100, false)], &[0, 1]
)]
#[case::without_promotion_the_long_task_starts_first(
    &[(1, false), (100, false)], &[1, 0]
)]
#[case::promoted_tasks_keep_rank_order_before_the_rest(
    &[(1, true), (5, true), (100, false)], &[1, 0, 2]
)]
#[tokio::test(flavor = "multi_thread")]
async fn promoted_tasks_start_before_regular_ones_by_rank_within_a_group(
    #[case] tasks: &[(u32, bool)],
    #[case] expected: &[usize],
) {
    let dag = TaskDag::from_independent(tasks);
    let order = dag.run_at_concurrency(1).await;
    assert_eq!(order, expected);
}

/// The variable `A` and the `PATH` that a task is handed.
type Handed = (Option<&'static str>, Option<&'static str>);

#[rstest]
#[case::no_layers(None, None, CapFlag::Off, None, (None, None))]
#[case::shard_only(
    Some("shard"), None, CapFlag::Off, None, (Some("shard"), None)
)]
#[case::overlay_only(
    None, Some("overlay"), CapFlag::Off, None, (Some("overlay"), None)
)]
#[case::overlay_beats_shard(
    Some("shard"), Some("overlay"), CapFlag::Off, None, (Some("overlay"), None)
)]
#[case::export_only(
    None, None, CapFlag::On, None, (Some("export"), Some("/exported"))
)]
#[case::export_beats_shard(
    Some("shard"), None, CapFlag::On, None, (Some("export"), Some("/exported"))
)]
#[case::overlay_beats_export_and_shard(
    Some("shard"),
    Some("overlay"),
    CapFlag::On,
    None,
    (Some("overlay"), Some("/exported"))
)]
#[case::base_path_without_export(
    None, None, CapFlag::Off, Some("/base"), (None, None)
)]
#[case::export_path_precedes_base(
    None,
    None,
    CapFlag::On,
    Some("/base"),
    (Some("export"), Some("/exported:/base"))
)]
fn layers_decide_the_variable_and_the_path(
    #[case] shard: Option<&str>,
    #[case] overlay: Option<&str>,
    #[case] exports: CapFlag,
    #[case] base_path: Option<&str>,
    #[case] expected: Handed,
) {
    let task = TaskKey {
        package: "p".into(),
        task: "build".into(),
    };
    let mut entry = build_timed_entry(&[(task.clone(), 1)]);
    let name = EnvVar::from("A");
    entry.needs.insert(CapName::from("db"), exports);
    if let Some(value) = shard {
        entry.env.insert(name.clone(), Rendered::from(value));
    }
    if let Some(value) = overlay {
        let first = entry.tasks.first_mut().unwrap();
        first.env.insert(name, Rendered::from(value));
    }
    let scheduler = ShardScheduler::new(
        &entry,
        Arc::new(ExportingSetups),
        base_path.map(String::from),
    );
    let needs = BTreeSet::from([CapName::from("db")]);
    scheduler.set_needs(&TaskNeeds(BTreeMap::from([(task.clone(), needs)])));
    let id = turborepo_task_id::TaskId::from(&task);
    if let Gate::Wait(gate) = scheduler.gate(&id) {
        futures::executor::block_on(gate).unwrap();
    }
    let env = scheduler.env(&id);
    let read = |name: &str| {
        let set = env.iter().rfind(|(found, _)| found == name);
        set.map(|(_, value)| value.as_str())
    };
    assert_eq!((read("A"), read("PATH")), expected);
}

#[rstest]
#[case::reaches_a_task_without_needs(
    CapFlag::Off, (Some("before"), Some("/before:/base"))
)]
#[case::the_tasks_own_exports_follow(
    CapFlag::On, (Some("export"), Some("/before:/exported:/base"))
)]
fn before_tasks_exports_reach_every_task_and_turbos_own_run(
    #[case] exports: CapFlag,
    #[case] expected: Handed,
) {
    let task = TaskKey {
        package: "p".into(),
        task: "build".into(),
    };
    let mut entry = build_timed_entry(&[(task.clone(), 1)]);
    entry.needs.insert(CapName::from("db"), exports);
    let before = SetupExports {
        env: BTreeMap::from([(EnvVar::from("A"), String::from("before"))]),
        path: vec!["/before".into()],
    };
    let scheduler = ShardScheduler::new(
        &entry,
        Arc::new(ExportingSetups),
        Some(String::from("/base")),
    )
    .with_before_exports(before);
    let needs = BTreeSet::from([CapName::from("db")]);
    scheduler.set_needs(&TaskNeeds(BTreeMap::from([(task.clone(), needs)])));
    let id = turborepo_task_id::TaskId::from(&task);
    if let Gate::Wait(gate) = scheduler.gate(&id) {
        futures::executor::block_on(gate).unwrap();
    }
    let read = |env: &[(String, String)], name: &str| {
        let set = env.iter().rfind(|(found, _)| found == name);
        set.map(|(_, value)| value.to_owned())
    };
    let handed = |env: &[(String, String)]| (read(env, "A"), read(env, "PATH"));
    let want =
        |(a, path): Handed| (a.map(String::from), path.map(String::from));
    assert_eq!(handed(&scheduler.env(&id)), want(expected));
    assert_eq!(
        handed(&scheduler.render_run_environment()),
        want((Some("before"), Some("/before:/base")))
    );
}
