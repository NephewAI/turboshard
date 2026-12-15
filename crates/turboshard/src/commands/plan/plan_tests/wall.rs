//! Cost-first packing: a free fleet takes work up to the wall target, scaled by
//! its time factor, and the paid pool takes the rest.

use rstest::rstest;

use super::helpers::plan_workspaces::{
    CHAIN, FREE, Fleet, PlanCase, Reply, Token::Run,
};

const ONE_FREE: Reply = Reply::Runners(&[FREE]);

/// Counts the tasks that the plan sends to the free fleet and to the paid
/// pool. The chain has a unit of three tasks, which takes 300 seconds at 100
/// seconds a task, and a unit of two, which takes 400 seconds.
fn count_tasks(case: &PlanCase, wall: &str, factor: &str) -> (usize, usize) {
    let setup = case.serve_fleets(&ONE_FREE, &[Fleet::repository(Run, 0)]);
    let config = format!(
        "tasks: [build, test]\n{wall}\
         weights: {{ default-seconds: 100 }}\n\
         pools:\n  box: {{ runs-on: x, shard: {{ concurrency: 1 }} }}\n  \
         f0:\n    runs-on: label-0\n    \
         priority: 100\n    cost: 0\n    \
         shard: {{ concurrency: 1, time-factor: {factor} }}\n    \
         capacity: {{ repo-runners: true, labels: [x] }}\n"
    );
    case.write(".github/turboshard.yml", &config);
    let entries = case.plan(&setup).entries();
    let on = |pool: &str| {
        let shards = entries.iter().filter(|e| e.pool.to_string() == pool);
        shards.map(|shard| shard.tasks.len()).sum()
    };
    (on("f0"), on("box"))
}

#[rstest]
#[case::no_target_balances_and_the_free_fleet_takes_the_heaviest(
    "", "1", (4, 3)
)]
#[case::a_roomy_target_keeps_everything_on_the_free_fleet(
    "wall-target-seconds: 10000\n", "1", (5, 0)
)]
#[case::a_target_only_the_light_unit_meets_leaves_the_heavy_one_paid(
    "wall-target-seconds: 350\n", "1", (3, 4)
)]
#[case::a_target_that_holds_one_unit_pays_for_the_other(
    "wall-target-seconds: 650\n", "1", (4, 3)
)]
#[case::a_slower_free_fleet_fits_less_within_the_same_target(
    "wall-target-seconds: 650\n", "2", (3, 4)
)]
fn the_free_fleet_fills_to_the_target_and_the_paid_pool_takes_the_rest(
    #[case] wall: &str,
    #[case] factor: &str,
    #[case] tasks: (usize, usize),
) {
    let case = PlanCase::open(&CHAIN);
    assert_eq!(count_tasks(&case, wall, factor), tasks);
}
