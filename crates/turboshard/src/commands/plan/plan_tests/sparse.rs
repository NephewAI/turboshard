//! Sparse checkouts: each shard gets the directories of its tasks' packages and
//! of what they depend on.

use rstest::rstest;

use super::helpers::plan_workspaces::{FORK, PlanCase, PlanSetup};
use crate::lib_tests::helpers::mock_github::MockGithub;

const BASE: &str = "/package.json";

/// Plans the fork with `middle` between the config's `tasks` and `pools` keys,
/// where `PKG3` stands for the name of package 3, and returns each shard's
/// `sparse` lines after the base, sorted by shard.
fn plan_sparse_sets(middle: &str, pool: &str) -> Vec<Vec<String>> {
    let case = PlanCase::open(&FORK);
    let middle = middle.replace("PKG3", &MockGithub(case.id).package_name(3));
    let config = format!(
        "tasks: [build, test]\n{middle}\
         pools: {{ box: {{ runs-on: x{pool} }} }}\n"
    );
    case.write(".github/turboshard.yml", &config);
    let setup = PlanSetup::for_run(1).with_input("shards", "per-task");
    let entries = case.plan(&setup).entries();
    let mut sets: Vec<Vec<String>> = entries
        .iter()
        .map(|entry| {
            let lines = entry.sparse.lines();
            lines
                .filter(|line| *line != BASE)
                .map(str::to_owned)
                .collect()
        })
        .collect();
    sets.sort();
    sets
}

/// Lists the directory patterns of these packages, then the extras.
fn dirs(packages: &[&str], extra: &[&str]) -> Vec<String> {
    let dirs = packages.iter().map(|at| format!("/packages/p{at}/"));
    dirs.chain(extra.iter().map(|line| (*line).to_owned()))
        .collect()
}

#[rstest]
#[case::each_shard_takes_its_packages_and_their_dependencies(
    "sparse-checkout: { base: [/package.json], max-share: 100 }\n",
    "",
    vec![dirs(&["0", "1"], &[]), dirs(&["0", "1", "3"], &[]), dirs(&["2"], &[])]
)]
#[case::a_shard_over_the_default_half_checks_out_everything(
    "sparse-checkout: { base: [/package.json] }\n",
    "",
    vec![Vec::new(), dirs(&["0", "1"], &[]), dirs(&["2"], &[])]
)]
#[case::a_share_of_exactly_the_shards_reach_keeps_every_set(
    "sparse-checkout: { base: [/package.json], max-share: 75 }\n",
    "",
    vec![dirs(&["0", "1"], &[]), dirs(&["0", "1", "3"], &[]), dirs(&["2"], &[])]
)]
#[case::an_extra_for_a_package_joins_only_its_shards(
    "sparse-checkout:\n  base: [/package.json]\n  max-share: 100\n  \
     extra: { packages: { PKG3: [/fixtures/] } }\n",
    "",
    vec![
        dirs(&["0", "1"], &[]),
        dirs(&["0", "1", "3"], &["/fixtures/"]),
        dirs(&["2"], &[]),
    ]
)]
#[case::an_extra_for_a_task_name_joins_every_shard_with_the_task(
    "sparse-checkout:\n  base: [/package.json]\n  max-share: 100\n  \
     extra: { tasks: { test: [/shared/] } }\n",
    "",
    vec![
        dirs(&["0", "1", "3"], &["/shared/"]),
        dirs(&["0", "1"], &["/shared/"]),
        dirs(&["2"], &["/shared/"]),
    ]
)]
#[case::a_full_pool_checks_out_everything(
    "sparse-checkout: { base: [/package.json] }\n",
    ", checkout: full",
    vec![Vec::new(); 3]
)]
#[case::without_the_key_every_shard_checks_out_everything(
    "",
    "",
    vec![Vec::new(); 3]
)]
fn each_shard_gets_the_set_of_its_own_tasks_and_their_dependencies(
    #[case] middle: &str,
    #[case] pool: &str,
    #[case] sets: Vec<Vec<String>>,
) {
    assert_eq!(plan_sparse_sets(middle, pool), sets);
}
