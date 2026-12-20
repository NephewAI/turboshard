//! This module checks that a setup held back by a `before:` task starts only
//! after that task ends well, and never when it fails or never ends.

use std::collections::{BTreeMap, BTreeSet};

use rstest::rstest;
use turboshard_plan::{CapName, TaskEnd, TaskKey};

use super::helpers::{SceneBuilder, TestRepo, pick_caps};
use crate::{RunningSetups, SetupRecipe};

fn succeed(running: &RunningSetups, task: &TaskKey) {
    running.note_task_end(task, TaskEnd::from(true));
}

fn fail(running: &RunningSetups, task: &TaskKey) {
    running.note_task_end(task, TaskEnd::from(false));
}

fn never_end(running: &RunningSetups, _: &TaskKey) {
    running.close_waiting_holds();
}

#[rstest]
#[case::the_task_succeeds(succeed, true)]
#[case::the_task_fails(fail, false)]
#[case::the_task_never_ends(never_end, false)]
#[tokio::test(flavor = "multi_thread")]
async fn a_held_setup_starts_only_after_its_task_ends_well(
    #[case] end: fn(&RunningSetups, &TaskKey),
    #[case] ready: bool,
) {
    let repo = TestRepo::new().unwrap();
    let setup = SetupRecipe::from_steps_yaml(
        "emulator",
        "- shell: bash\n  run: echo booted\n",
    );
    let task: TaskKey = "app#build".parse().unwrap();
    let holds = BTreeMap::from([(
        CapName::from("emulator"),
        BTreeSet::from([task.clone()]),
    )]);
    let contexts = SceneBuilder::from_repo(&repo).build_contexts().unwrap();
    let running = TestRepo::start_held_setups_with(
        vec![setup],
        &["emulator"],
        &holds,
        contexts,
    );
    end(&running, &task);
    let waited = running.wait_for(&pick_caps(&["emulator"])).await;
    assert_eq!(waited.is_ok(), ready, "{waited:?}");
}
