//! Properties of the scheduler's task order, setup gates and environment.

mod helpers;

use bolero::check;

use self::helpers::dag::TaskDag;
use self::helpers::layers::LayerCases;
use crate::lib_tests::helpers::workspace_runs::block_on_case;

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_is_ready_and_nothing_ready_sorts_before_it() {
    check!().with_type::<TaskDag>().for_each(|dag| {
        let order = block_on_case(dag.run_at_concurrency(1));
        assert!(dag.is_well_ordered(&order), "{order:?}");
    });
}

#[test]
fn layers_decide_the_variable_and_the_path() {
    check!()
        .exhaustive()
        .with_type::<LayerCases>()
        .for_each(|layers| {
            let env = layers.read_scheduled_env();
            let read = |name: &str| {
                let set = env.iter().rfind(|(found, _)| found == name);
                set.map(|(_, value)| value.as_str())
            };
            assert_eq!(read("A"), layers.expected_a_value());
            assert_eq!(read("PATH"), layers.expected_path_value());
        });
}
