//! Properties of the scheduler's order, gates and environment.

mod dag;
mod layers;
mod recorder;

use bolero::check;

use std::sync::Arc;

use turboshard_plan::TaskKey;

use self::dag::TaskDag;
use self::layers::LayerCases;
use self::recorder::ScheduleRecorder;
use super::{InheritedPath, ShardScheduler};
use crate::tests::support::{block_on_case, build_timed_entry};

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_is_ready_and_nothing_ready_sorts_before_it() {
    check!().with_type::<TaskDag>().for_each(|dag| {
        let order = block_on_case(dag.run_at_concurrency(1));
        assert!(dag.is_well_ordered(&order), "{order:?}");
    });
}

#[test]
fn an_overlay_beats_an_export_which_beats_the_shard_environment() {
    check!()
        .exhaustive()
        .with_type::<LayerCases>()
        .for_each(|layers| {
            assert_eq!(
                layers.read_scheduled_a_value().as_deref(),
                layers.expected_a_value()
            );
        });
}

#[test]
fn the_path_starts_with_the_exported_directories_then_the_base() {
    check!()
        .exhaustive()
        .with_type::<LayerCases>()
        .for_each(|layers| {
            assert_eq!(
                layers.read_scheduled_path_value().as_deref(),
                layers.expected_path_value()
            );
        });
}

#[test]
fn a_scheduler_debug_names_its_tasks() {
    check!().with_type::<u8>().for_each(|seconds| {
        let key = TaskKey {
            package: "p".into(),
            task: "build".into(),
        };
        let entry = build_timed_entry(&[(key, u32::from(*seconds))]);
        let readiness = Arc::new(ScheduleRecorder::default());
        let scheduler =
            ShardScheduler::new(&entry, readiness, InheritedPath::default());
        let text = format!("{scheduler:?}");
        assert!(text.starts_with("ShardScheduler") && text.contains("build"));
    });
}
