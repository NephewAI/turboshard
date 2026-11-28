//! Properties of the scheduler's order, gates and environment.

mod dag;
mod layers;
mod recorder;

use bolero::check;

use std::sync::Arc;

use turboshard_plan::TaskKey;

use self::dag::Dag;
use self::layers::Layers;
use self::recorder::Recorder;
use super::{BasePath, ShortestFirst};
use crate::turbo::tests::support::{Block, Entries};

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_is_ready_and_nothing_ready_sorts_before_it() {
    check!().with_type::<Dag>().for_each(|dag| {
        let order = Block::on(dag.order(1));
        assert!(dag.well_ordered(&order), "{order:?}");
    });
}

#[test]
fn an_overlay_beats_an_export_which_beats_the_shard_environment() {
    check!()
        .exhaustive()
        .with_type::<Layers>()
        .for_each(|layers| {
            assert_eq!(layers.given().as_deref(), layers.expected());
        });
}

#[test]
fn the_path_starts_with_the_exported_directories_then_the_base() {
    check!()
        .exhaustive()
        .with_type::<Layers>()
        .for_each(|layers| {
            assert_eq!(layers.path().as_deref(), layers.expected_path());
        });
}

#[test]
fn a_scheduler_debug_names_its_tasks() {
    check!().with_type::<u8>().for_each(|seconds| {
        let key = TaskKey {
            package: "p".into(),
            task: "build".into(),
        };
        let entry = Entries::timed(&[(key, u32::from(*seconds))]);
        let readiness = Arc::new(Recorder::default());
        let scheduler =
            ShortestFirst::new(&entry, readiness, BasePath::default());
        let text = format!("{scheduler:?}");
        assert!(text.starts_with("ShortestFirst") && text.contains("build"));
    });
}
